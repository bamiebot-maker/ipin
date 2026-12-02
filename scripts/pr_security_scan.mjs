import fs from 'node:fs';
import path from 'node:path';

const ROOT = process.cwd();
const IGNORE_DIRS = new Set([
  'node_modules',
  '.git',
  'dist',
  'target',
  '.wrangler',
  '.firebase',
  'test_snapshots',
]);

const ALLOWED_SRC_DOMAINS = new Set([
  'horizon-testnet.stellar.org',
  'horizon.stellar.org',
  'soroban-testnet.stellar.org',
  'friendbot.stellar.org',
  'stellar.expert',
  'lnuohtiskhpbxpvrlocc.supabase.co',
  'api.paystack.co',
  'wa.me',
  'images.unsplash.com',
  'ipin.web.app',
  'api.pollar.xyz',
]);

const DISALLOWED_BINARY_EXTENSIONS = new Set([
  '.exe',
  '.dll',
  '.so',
  '.dylib',
  '.bat',
  '.cmd',
  '.ps1',
  '.vbs',
  '.scr',
  '.msi',
  '.apk',
  '.jar',
]);

const findings = [];

function addFinding(severity, file, line, message) {
  findings.push({ severity, file, line, message });
}

function walkFiles(dir, results = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (IGNORE_DIRS.has(entry.name)) continue;
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      walkFiles(fullPath, results);
    } else {
      results.push(fullPath);
    }
  }
  return results;
}

function checkPackageJson() {
  const pkgPath = path.join(ROOT, 'package.json');
  if (!fs.existsSync(pkgPath)) return;
  const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'));
  const scripts = pkg.scripts || {};

  const dangerousHooks = ['preinstall', 'install', 'postinstall', 'preuninstall', 'postuninstall'];
  for (const hook of dangerousHooks) {
    if (scripts[hook]) {
      addFinding('CRITICAL', 'package.json', 1, `Unexpected npm lifecycle script "${hook}": ${scripts[hook]}`);
    }
  }

  for (const [name, cmd] of Object.entries(scripts)) {
    if (/(curl\s|wget\s|powershell|Invoke-WebRequest|bash\s+-c|sh\s+-c|eval\(|base64\s+-d)/i.test(cmd)) {
      addFinding('CRITICAL', 'package.json', 1, `Suspicious shell command in script "${name}": ${cmd}`);
    }
  }
}

function scanTextFile(relPath, content) {
  const lines = content.split(/\r?\n/);
  const isScannerSelf = relPath === 'scripts/pr_security_scan.mjs';
  const isTestFile = /\.test\.(ts|tsx|js|rs)$/.test(relPath) || relPath.startsWith('contracts/escrow/src/test');
  const isSrc = relPath.startsWith('src/');
  const isContractRs = relPath.startsWith('contracts/') && relPath.endsWith('.rs');

  if (isScannerSelf) return;

  lines.forEach((line, idx) => {
    const lineNum = idx + 1;

    // 1. Secret / Private Key leak detection
    if (/\bS[A-Z2-7]{55}\b/.test(line)) {
      addFinding('CRITICAL', relPath, lineNum, 'Potential hardcoded Stellar secret seed (S...) detected');
    }
    if (/\b(AKIA[0-9A-Z]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{20,}|xox[baprs]-[0-9A-Za-z-]{10,})\b/.test(line)) {
      addFinding('CRITICAL', relPath, lineNum, 'Potential hardcoded API token or cloud credential detected');
    }
    if (/service_role/i.test(line) && !relPath.endsWith('.md')) {
      addFinding('HIGH', relPath, lineNum, 'Reference to Supabase service_role key in source code');
    }

    // 2. Code obfuscation & dynamic execution (especially in src/ and scripts/)
    if (!relPath.endsWith('.md') && !isTestFile) {
      if (/\beval\s*\(/.test(line) || /\bnew\s+Function\s*\(/.test(line)) {
        addFinding('CRITICAL', relPath, lineNum, 'Dynamic code execution (eval / new Function) detected');
      }
      if (/(\\x[0-9a-fA-F]{2}){8,}/.test(line) || /(\\u[0-9a-fA-F]{4}){8,}/.test(line)) {
        addFinding('CRITICAL', relPath, lineNum, 'Obfuscated hex/unicode payload sequence detected');
      }
      if (/navigator\.sendBeacon\s*\(/.test(line)) {
        addFinding('HIGH', relPath, lineNum, 'Unexpected navigator.sendBeacon call detected');
      }
    }

    // 3. Frontend supply-chain & drainer guards
    if (isSrc) {
      if (/\b(child_process|node:child_process|execSync|spawnSync)\b/.test(line)) {
        addFinding('CRITICAL', relPath, lineNum, 'Node child_process usage inside browser src/ is disallowed');
      }
      if (/<script[\s>]/i.test(line) && !relPath.endsWith('.html')) {
        addFinding('HIGH', relPath, lineNum, 'Inline <script> tag injection pattern detected in src/');
      }

      // Check outbound URLs in src/ against strict domain allowlist
      const urlMatches = line.matchAll(/https?:\/\/([a-zA-Z0-9.-]+)/g);
      for (const m of urlMatches) {
        const host = m[1].toLowerCase();
        const isAllowed =
          ALLOWED_SRC_DOMAINS.has(host) ||
          host.endsWith('.supabase.co') ||
          host.endsWith('.stellar.org') ||
          host.endsWith('.pollar.xyz');
        if (!isAllowed) {
          addFinding(
            'HIGH',
            relPath,
            lineNum,
            `Unapproved outbound URL host "${host}" in src/ (must be explicitly allowlisted for PR merge)`
          );
        }
      }
    }

    // 4. Soroban smart contract safety checks
    if (isContractRs && !isTestFile) {
      if (/\bunsafe\s*\{/.test(line)) {
        addFinding('CRITICAL', relPath, lineNum, 'Unsafe Rust block is prohibited inside Soroban smart contracts');
      }
    }
  });
}

function main() {
  checkPackageJson();

  const files = walkFiles(ROOT);
  for (const fullPath of files) {
    const relPath = path.relative(ROOT, fullPath).replace(/\\/g, '/');
    const ext = path.extname(fullPath).toLowerCase();

    if (DISALLOWED_BINARY_EXTENSIONS.has(ext)) {
      addFinding('CRITICAL', relPath, 0, `Unapproved binary/executable file "${ext}" detected in repository`);
      continue;
    }

    if (/\.(ts|tsx|js|mjs|cjs|rs|json|yml|yaml|html|py)$/.test(ext)) {
      const content = fs.readFileSync(fullPath, 'utf8');
      scanTextFile(relPath, content);
    }
  }

  if (findings.length > 0) {
    console.error('\n[PR Security & Malware Scanner] FAILED with findings:\n');
    for (const f of findings) {
      console.error(`  [${f.severity}] ${f.file}:${f.line} — ${f.message}`);
    }
    console.error('');
    process.exit(1);
  }

  console.log('[PR Security & Malware Scanner] PASSED: 0 malware, drainer, obfuscation, or secret issues found.');
}

main();
