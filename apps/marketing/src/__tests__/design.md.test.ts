import {describe, expect, it} from "vitest";
import {existsSync, readFileSync} from "node:fs";
import {resolve} from "node:path";
import {GET} from "../pages/design.md.ts";

describe("design.md API route", () => {
    it("returns 200 OK with text/markdown Content-Type", async () => {
        const res = (await GET({} as never)) as Response;
        expect(res.status).toBe(200);
        expect(res.headers.get("Content-Type")).toBe("text/markdown; charset=utf-8");
        expect(res.headers.get("Cache-Control")).toBe("public, max-age=3600");
    });

    it("serves valid markdown body content containing Profile Tailors design spec", async () => {
        const res = (await GET({} as never)) as Response;
        const body = await res.text();
        expect(body).toContain("name: Profile Tailors");
        expect(body).toContain("colors:");
        expect(body).toContain("typography:");
        expect(body).toContain('code: "a5S8EIeu"');
        const sourcePath = [resolve(process.cwd(), "../../docs/brand/theme-source.css"), resolve(process.cwd(), "docs/brand/theme-source.css")].find(existsSync);
        if (!sourcePath) throw new Error("Canonical brand theme is missing.");
        const source = readFileSync(sourcePath, "utf8");
        for (const [mode, selector] of [["light", /:root\s*\{([^}]+)\}/], ["dark", /\.dark\s*\{([^}]+)\}/]] as const) {
            const css = source.match(selector)?.[1];
            const published = body.match(new RegExp(`^  ${mode}:\\n((?:    .+\\n)+)`, "m"))?.[1];
            expect(css).toBeTruthy();
            expect(published).toBeTruthy();
            const colors = [...css!.matchAll(/--([\w-]+):\s*(oklch\([^;]+\));/g)];
            expect(colors).toHaveLength(33);
            for (const [, token, value] of colors) expect(published).toContain(`    ${token}: "${value}"`);
        }
    });
});
