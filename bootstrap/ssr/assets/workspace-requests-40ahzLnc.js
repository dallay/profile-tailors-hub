// resources/js/lib/workspace-requests.ts
var RequestError = class extends Error {
    status;

    constructor(status, message) {
        super(message);
        this.status = status;
    }
};

async function post(url, data, csrfToken) {
    const response = await fetch(url, {
        method: "POST",
        headers: {
            Accept: "application/json",
            "Content-Type": "application/json",
            "X-CSRF-TOKEN": csrfToken,
        },
        body: JSON.stringify(data),
    });
    if (!response.ok)
        throw new RequestError(
            response.status,
            {
                403: "This action is not permitted. Check your password if confirmation was required.",
                404: "This workspace or invitation is no longer available.",
                409: "This action conflicts with the workspace’s current membership.",
                422: "Check the information you entered and try again.",
                429: "Too many attempts. Please wait before trying again.",
            }[response.status] || "The request could not be completed.",
        );
    return response.json();
}

function message(error) {
    return error instanceof Error ? error.message : "Something went wrong.";
}

export {message as n, post as r, RequestError as t};

//# sourceMappingURL=workspace-requests-40ahzLnc.js.map
