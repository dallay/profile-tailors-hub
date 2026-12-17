import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const cli = fileURLToPath(new URL('../../scripts/bootstrap-docs.mjs', import.meta.url));

function temp(t) {
    const dir = mkdtempSync(join(tmpdir(), 'hub-docs-'));
    t.after(() => rmSync(dir, { recursive: true, force: true }));
    return dir;
}

function run(cwd, ...args) {
    return spawnSync(process.execPath, [cli, ...args], { cwd, encoding: 'utf8' });
}

test('a preview lists documentation without writing anything', (t) => {
    const root = temp(t);
    const result = run(root, '--dry-run');
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /would create docs\/architecture\/adr\/template\.md/);
    assert.equal(existsSync(join(root, 'docs')), false);
});

test('one command creates a linked documentation kit and a reusable prompt', (t) => {
    const root = temp(t);
    const result = run(root);
    assert.equal(result.status, 0, result.stderr);
    const index = readFileSync(join(root, 'docs/README.md'), 'utf8');
    const links = [...index.matchAll(/\]\(([^)]+)\)/g)];
    assert.equal(links.length, 10);
    for (const [, target] of links) {
        assert.equal(existsSync(join(root, 'docs', target)), true, target);
    }
    const adr = readFileSync(join(root, 'docs/architecture/adr/template.md'), 'utf8');
    assert.match(adr, /Status:\*\* Proposed/);
    assert.match(adr, /Alternatives Considered/);
    const prompt = run(root, '--prompt');
    assert.equal(prompt.status, 0, prompt.stderr);
    assert.match(prompt.stdout, /mark it as TBD/);
});

test('a second run only creates missing files and preserves edited docs', (t) => {
    const root = temp(t);
    const existing = join(root, 'docs/architecture/adr');
    mkdirSync(existing, { recursive: true });
    const index = join(existing, 'README.md');
    writeFileSync(index, '# Existing ADR index\n');
    const first = run(root);
    assert.equal(first.status, 0, first.stderr);
    assert.match(first.stdout, /preserved docs\/architecture\/adr\/README\.md/);
    const second = run(root);
    assert.equal(second.status, 0, second.stderr);
    assert.doesNotMatch(second.stdout, /^created /m);
    assert.equal(readFileSync(index, 'utf8'), '# Existing ADR index\n');
});

test('a symlinked destination cannot redirect generated docs outside the project', (t) => {
    const root = temp(t);
    const outside = temp(t);
    symlinkSync(outside, join(root, 'docs'), process.platform === 'win32' ? 'junction' : 'dir');
    const result = run(root);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /not a real directory/);
    assert.equal(existsSync(join(outside, 'README.md')), false);
});

test('unknown options fail without writing files', (t) => {
    const root = temp(t);
    const result = run(root, '--force');
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /Usage:/);
    assert.equal(existsSync(join(root, 'docs')), false);
});
