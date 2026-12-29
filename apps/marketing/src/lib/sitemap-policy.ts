import {isLegalPublicationApproved} from "../legal/legal-publication";

const LEGAL_ROUTES = new Set(["/privacy/", "/terms/", "/cookies/", "/acceptable-use/"]);

/** Only index canonical public marketing pages, respecting legal publication approval. */
export function isSitemapUrl(url: string, legalApproved = isLegalPublicationApproved()): boolean {
    const {pathname, origin} = new URL(url);
    if (origin !== "https://profiletailors.com") return false;
    const route = pathname.replace(/^\/es\//, "/");
    if (LEGAL_ROUTES.has(route)) return legalApproved;
    return route === "/" || route === "/accessibility/" || /^\/changelog\/(?:[^/]+\/)?$/.test(route);
}
