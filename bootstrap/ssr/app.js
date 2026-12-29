import {createInertiaApp} from "@inertiajs/vue3";
import createServer from "@inertiajs/vue3/server";
import {renderToString} from "vue/server-renderer";
// resources/js/app.ts
var renderPromise = createInertiaApp({
    resolve: async (name, page) => {
        const pages = /* #__PURE__ */ Object.assign({
            "./pages/Auth/ForgotPassword.vue": () => import("./assets/ForgotPassword-DbQRwFyo.js"),
            "./pages/Auth/Login.vue": () => import("./assets/Login-BTbx6xt9.js"),
            "./pages/Auth/Register.vue": () => import("./assets/Register-CXW32YrH.js"),
            "./pages/Auth/ResetPassword.vue": () => import("./assets/ResetPassword-xGwu9TLE.js"),
            "./pages/Auth/VerifyEmail.vue": () => import("./assets/VerifyEmail-DnBx05gv.js"),
            "./pages/Dashboard.vue": () => import("./assets/Dashboard-V-ftO7Yo.js"),
            "./pages/Error.vue": () => import("./assets/Error-BmUIbhFq.js"),
            "./pages/Feedback.vue": () => import("./assets/Feedback-mUpZpeqt.js"),
            "./pages/Links.vue": () => import("./assets/Links-BgVubW_U.js"),
            "./pages/NewsletterPublic.vue": () => import("./assets/NewsletterPublic-RbI75Oj_.js"),
            "./pages/NewsletterUnsubscribe.vue": () =>
                import("./assets/NewsletterUnsubscribe-VVwAKSG4.js"),
            "./pages/Newsletters.vue": () => import("./assets/Newsletters-z6WuRvWj.js"),
            "./pages/PlatformAdmin.vue": () => import("./assets/PlatformAdmin-B6KleF5f.js"),
            "./pages/Publishing.vue": () => import("./assets/Publishing-Cbz8Fy9e.js"),
            "./pages/Workspaces/Archived.vue": () => import("./assets/Archived-BAg-9Clr.js"),
            "./pages/Workspaces/Index.vue": () => import("./assets/Index-CCgryHj5.js"),
            "./pages/Workspaces/Settings.vue": () => import("./assets/Settings-DC4p8WQ_.js"),
            "./pages/Workspaces/WorkspaceShell.vue": () =>
                import("./assets/WorkspaceShell-QCwadQ_a.js").then((n) => n.n),
        });
        const module = await (pages[`./pages/${name}.vue`] || pages[`./Pages/${name}.vue`])?.();
        if (!module) throw new Error(`Page not found: ${name}`);
        return module.default ?? module;
    },
    serverHead: true,
    progress: {color: "#F53003"},
});
renderPromise.catch((error) => console.error(error));
var renderPage = async (page) => {
    return (await renderPromise)(page, renderToString);
};
createServer(renderPage);
export {renderPage as default};

//# sourceMappingURL=app.js.map
