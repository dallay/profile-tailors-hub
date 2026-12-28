import {createHash} from "node:crypto";
import {describe, expect, it} from "vitest";
import {isValidEmail} from "./waitlist-form-validator";

describe("isValidEmail", () => {
    it("accepts a normal-looking email", () => {
        expect(isValidEmail("user@example.com")).toBe(true);
    });

    it("rejects empty input", () => {
        expect(isValidEmail("")).toBe(false);
        expect(isValidEmail("   ")).toBe(false);
    });

    it("rejects missing @", () => {
        expect(isValidEmail("not-an-email")).toBe(false);
    });

    it("rejects missing domain dot", () => {
        expect(isValidEmail("user@example")).toBe(false);
    });

    it("rejects inputs over 320 chars", () => {
        const long = `${"a".repeat(310)}@example.com`;
        expect(isValidEmail(long)).toBe(false);
    });

    it("trims whitespace before validating", () => {
        expect(isValidEmail("  user@example.com  ")).toBe(true);
    });
    it("preserves the server-compatible grammar for punctuation, Unicode and repeated dots", () => {
        const cases: Array<[string, boolean]> = [
            ["a@b.c", true], ["a@.b", false], ["a@b.", false], ["a@...", true],
            ["a@b..c", true], ["a@@b.c", false], ["é@例.テスト", true],
            ["a b@c.d", false], ["a@b. c", false], ["a@b\t.c", false],
            ["a".repeat(316) + "@b.c", true], ["a".repeat(317) + "@b.c", false],
            ["a@" + ".".repeat(317), true], ["a@" + "b".repeat(318), false],
        ];
        for (const [candidate, expected] of cases) {
            expect(isValidEmail(candidate), candidate).toBe(expected);
        }
    });

    it("agrees with the existing grammar for exhaustive short inputs", () => {
        // Characterization digest from the original implementation at main 2b38e410.
        // 9,331 prefixes over a small alphabet include every placement of @, dots and whitespace.
        const alphabet = ["a", ".", "@", " ", "\t", "é"];
        const results: string[] = [];

        function compare(prefix: string, remaining: number) {
            results.push(isValidEmail(prefix) ? "1" : "0");
            if (remaining > 0) for (const char of alphabet) compare(prefix + char, remaining - 1);
        }

        compare("", 5);
        expect(results).toHaveLength(9331);
        expect(createHash("sha256").update(results.join("")).digest("hex")).toBe(
            "da40135a20696f17e214d6b12999f167e1382aa35f6f7c2cc4a6977a177436fd",
        );
    });
});
