export const id = 494;
export const ids = [494];
export const modules = {

/***/ 63494:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   binaryBunLockReference: () => (/* binding */ binaryBunLockReference),
/* harmony export */   loadNpmProject: () => (/* binding */ loadNpmProject)
/* harmony export */ });
/* harmony import */ var node_path__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(76760);
/* harmony import */ var _paths_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(63225);
/* harmony import */ var _lockfiles_index_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(12829);
/* harmony import */ var _lockfiles_shared_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(11149);
/* harmony import */ var _manifest_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(69182);
/* harmony import */ var _read_optional_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(40262);






function binaryBunLockReference(path) {
    return {
        component: "bun.lockb",
        reference: "bun.lockb",
        reason: "the lockfile is binary (bun.lockb), which Offing does not parse; run `bun install` with Bun 1.2+ to generate a text bun.lock file",
        location: { path, line: 1 },
    };
}
/**
 * The root project is "", each workspace is its relative directory. A workspace without its own lockfile resolves
 * against the root's, which is where npm, pnpm, and Yarn put the one shared lockfile.
 */
async function loadNpmProject(root, directory, rootManifest, rootLock, unclassified) {
    const manifestPath = (0,node_path__WEBPACK_IMPORTED_MODULE_0__.resolve)(root, directory, "package.json");
    const contents = directory === "" ? rootManifest : await (0,_read_optional_js__WEBPACK_IMPORTED_MODULE_4__/* .readOptional */ .T)(manifestPath);
    if (!contents)
        return undefined;
    let manifest;
    try {
        manifest = (0,_manifest_js__WEBPACK_IMPORTED_MODULE_5__/* .parsePackageManifest */ .Zi)(contents);
    }
    catch (error) {
        // A malformed root manifest has always been an error; a malformed workspace manifest is skipped so one bad package does not hide the rest.
        if (directory === "")
            throw error;
        return undefined;
    }
    let own = (0,_lockfiles_shared_js__WEBPACK_IMPORTED_MODULE_3__/* .emptyLockData */ .Xx)();
    if (directory !== "") {
        own = await (0,_lockfiles_index_js__WEBPACK_IMPORTED_MODULE_2__.collectLockData)((0,node_path__WEBPACK_IMPORTED_MODULE_0__.resolve)(root, directory));
        const lockbPath = (0,node_path__WEBPACK_IMPORTED_MODULE_0__.resolve)(root, directory, "bun.lockb");
        if ((await (0,_read_optional_js__WEBPACK_IMPORTED_MODULE_4__/* .readOptional */ .T)(lockbPath)) !== undefined) {
            unclassified.push(binaryBunLockReference((0,_paths_js__WEBPACK_IMPORTED_MODULE_1__/* .relativePosix */ .Yn)(root, lockbPath)));
        }
    }
    const { resolved, graph } = (0,_lockfiles_shared_js__WEBPACK_IMPORTED_MODULE_3__/* .mergeLockData */ .Ir)(rootLock, own);
    return { directory, manifestPath, contents, manifest, resolved, graph };
}
//# sourceMappingURL=project.js.map

/***/ })

};
