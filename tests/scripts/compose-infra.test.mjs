import assert from 'node:assert/strict';
import {chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync,} from 'node:fs';
import {delimiter, join} from 'node:path';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';

const root = fileURLToPath(new URL('../../', import.meta.url));

test('PostgreSQL stays isolated from profiletailors and uses the dedicated host-access network', () => {
    const postgresCompose = readFileSync(join(root, 'infra/postgres/compose.yaml'), 'utf8');
    const hubCompose = readFileSync(join(root, 'infra/apps/hub/compose.yaml'), 'utf8');

    assert.match(postgresCompose, /networks:\s*\n\s*- database\s*\n\s*\n/);
    assert.doesNotMatch(postgresCompose, /networks:[\s\S]*-\s+profiletailors/);
    assert.match(hubCompose, /db:[\s\S]*?networks:\s*\n\s*database:\s*\{\}\s*\n\s*postgres-host-access:\s*\{\}/);
    assert.doesNotMatch(hubCompose, /profiletailors/);
});

test('local Compose helpers preserve credentials and expose development logs safely', async (suite) => {
    mkdirSync(join(root, 'tmp'), {recursive: true});
    const temporaryRoot = mkdtempSync(join(root, 'tmp', 'compose-infra-test-'));

    try {
        const scripts = join(temporaryRoot, 'scripts');
        const infra = join(temporaryRoot, 'infra');
        const bin = join(temporaryRoot, 'bin');
        mkdirSync(scripts);
        mkdirSync(infra);
        mkdirSync(bin);
        copyFileSync(join(root, 'scripts/ensure-compose-env.sh'), join(scripts, 'ensure-compose-env.sh'));
        copyFileSync(join(root, 'scripts/dev-with-logs.sh'), join(scripts, 'dev-with-logs.sh'));
        copyFileSync(join(root, 'infra/.env.example'), join(infra, '.env.example'));

        const openssl = join(bin, 'openssl');
        writeFileSync(openssl, "#!/bin/sh\nprintf '%s\\n' '0123456789abcdef0123456789abcdef0123456789abcdef'\n");
        chmodSync(openssl, 0o755);
        const env = {...process.env, PATH: `${bin}${delimiter}${process.env.PATH ?? ''}`};
        const helper = join(scripts, 'ensure-compose-env.sh');

        await suite.test('preserves whitespace-prefixed passwords and prepares the Alloy log directory', () => {
            const envFile = join(temporaryRoot, '.env');
            writeFileSync(envFile, '  POSTGRES_PASSWORD=custom-local\nGRAFANA_ADMIN_PASSWORD=admin\n');

            const result = spawnSync('/bin/sh', [helper, envFile], {encoding: 'utf8', env});
            assert.equal(result.status, 0, result.stderr);
            assert.match(readFileSync(envFile, 'utf8'), /POSTGRES_PASSWORD=custom-local/);
            assert.match(
                readFileSync(envFile, 'utf8'),
                /GRAFANA_ADMIN_PASSWORD=0123456789abcdef0123456789abcdef0123456789abcdef/,
            );

            const logs = statSync(join(temporaryRoot, 'tmp/logs'));
            assert.equal(logs.mode & 0o777, 0o755);
            if (typeof process.getuid === 'function') {
                assert.equal(logs.uid, process.getuid());
            }
        });

        await suite.test('stops when Grafana password generation fails', () => {
            const envFile = join(temporaryRoot, 'failed-openssl.env');
            const original = 'POSTGRES_PASSWORD=custom-local\nGRAFANA_ADMIN_PASSWORD=\n';
            writeFileSync(envFile, original);
            writeFileSync(openssl, "#!/bin/sh\nprintf 'openssl failed\\n' >&2\nexit 7\n");
            chmodSync(openssl, 0o755);

            const result = spawnSync('/bin/sh', [helper, envFile], {encoding: 'utf8', env});
            assert.notEqual(result.status, 0);
            assert.equal(readFileSync(envFile, 'utf8'), original);
        });

        await suite.test('appends readable logs when development restarts under a restrictive umask', () => {
            const project = join(temporaryRoot, 'dev-project');
            const devScripts = join(project, 'scripts');
            const devBin = join(project, 'bin');
            const logs = join(project, 'tmp/logs');
            mkdirSync(devScripts, {recursive: true});
            mkdirSync(devBin);
            mkdirSync(logs, {recursive: true, mode: 0o700});
            copyFileSync(join(root, 'scripts/dev-with-logs.sh'), join(devScripts, 'dev-with-logs.sh'));
            const logFile = join(logs, 'development.log');
            writeFileSync(logFile, 'previous session\n', {mode: 0o600});
            chmodSync(logFile, 0o600);
            const pnpm = join(devBin, 'pnpm');
            writeFileSync(pnpm, "#!/bin/sh\nprintf 'new session\\n'\n");
            chmodSync(pnpm, 0o755);

            const result = spawnSync(
                '/bin/bash',
                ['-c', 'umask 077; exec bash "$1"', 'test', join(devScripts, 'dev-with-logs.sh')],
                {cwd: project, encoding: 'utf8', env: {...env, PATH: `${devBin}${delimiter}${env.PATH}`}},
            );

            assert.equal(result.status, 0, result.stderr);
            assert.equal(readFileSync(logFile, 'utf8'), 'previous session\nnew session\n');
            assert.equal(statSync(logs).mode & 0o777, 0o755);
            assert.equal(statSync(logFile).mode & 0o777, 0o644);
        });

        await suite.test('returns each WireMock profile picture inline from its SVG source', () => {
            const profiles = [
                ['linkedin/060-userinfo.json', 'picture', 'linkedin-profile-pic.svg'],
                ['threads/073-user-profile.json', 'threads_profile_picture_url', 'threads-profile-pic.svg'],
            ];
            for (const [mappingFile, field, svg] of profiles) {
                const mapping = JSON.parse(
                    readFileSync(join(root, 'infra/wiremock/mappings', mappingFile), 'utf8'),
                );
                const source = readFileSync(join(root, 'infra/wiremock/__files', svg)).toString('base64');
                assert.equal(
                    mapping.response.jsonBody[field],
                    `data:image/svg+xml;base64,${source}`,
                    `${mappingFile} must embed ${svg}; regenerate it as infra/wiremock/README.md describes`,
                );
            }
        });
    } finally {
        rmSync(temporaryRoot, {recursive: true, force: true});
    }
});