import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {test} from "node:test";
import {fileURLToPath} from "node:url";
import {computeBuildInfo} from "../../scripts/compute-build-info.mjs";

const marketingPackage = fileURLToPath(new URL("../../apps/marketing/package.json", import.meta.url));
const root = fileURLToPath(new URL("../../", import.meta.url));

test("marketing build time follows SOURCE_DATE_EPOCH", () => {
    const options = {sourceDateEpoch: "1800000000"};
    const first = computeBuildInfo(marketingPackage, options);
    const second = computeBuildInfo(marketingPackage, options);

    assert.equal(first.buildTime, "2027-01-15T08:00:00.000Z");
    assert.deepEqual(second, first);
});

test("marketing build time defaults to the current commit timestamp", () => {
    const commitTime = execFileSync("/usr/bin/git", ["show", "-s", "--format=%cI", "HEAD"], {
        cwd: root,
    })
        .toString()
        .trim();

    assert.equal(
        computeBuildInfo(marketingPackage, {sourceDateEpoch: null}).buildTime,
        new Date(commitTime).toISOString(),
    );
});