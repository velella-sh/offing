export const id = 922;
export const ids = [922];
export const modules = {

/***/ 45527:
/***/ ((__unused_webpack___webpack_module__, __webpack_exports__, __webpack_require__) => {

/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   E6: () => (/* binding */ buildPurlIndex),
/* harmony export */   Lh: () => (/* binding */ buildProductPurlIndex)
/* harmony export */ });
/* unused harmony export lookupByPurl */
/* harmony import */ var _purl_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(15345);
/* @ts-self-types="./index-build.d.ts" */
var p=Object.defineProperty;var o=(r,t)=>p(r,"name",{value:t,configurable:!0});function buildPurlIndex(r){const t=new Map;for(const e of r){const n=(0,_purl_js__WEBPACK_IMPORTED_MODULE_0__/* .purlIdentity */ .we)(e.purl),i=t.get(n);i?i.push(e):t.set(n,[e])}return t}o(buildPurlIndex,"buildPurlIndex");function buildProductPurlIndex(r){const t=new Map;for(const e of r){const n=(0,_purl_js__WEBPACK_IMPORTED_MODULE_0__/* .purlIdentity */ .we)(e.purl);t.set(n,e)}return t}o(buildProductPurlIndex,"buildProductPurlIndex");function lookupByPurl(r,t){let e;try{const n=(0,_purl_js__WEBPACK_IMPORTED_MODULE_0__/* .parsePurl */ .$l)((0,_purl_js__WEBPACK_IMPORTED_MODULE_0__/* .normalizePurl */ .P9)(t));e=(0,_purl_js__WEBPACK_IMPORTED_MODULE_0__/* .purlIdentity */ .we)(n.type==="githubactions"?{...n,type:"github"}:n)}catch{return}return r.get(e)}o(lookupByPurl,"lookupByPurl");


/***/ }),

/***/ 37922:
/***/ ((__webpack_module__, __webpack_exports__, __webpack_require__) => {

__webpack_require__.a(__webpack_module__, async (__webpack_handle_async_dependencies__, __webpack_async_result__) => { try {
__webpack_require__.r(__webpack_exports__);
/* harmony export */ __webpack_require__.d(__webpack_exports__, {
/* harmony export */   LOOKUP_SCHEMA_VERSION: () => (/* binding */ LOOKUP_SCHEMA_VERSION),
/* harmony export */   LookupError: () => (/* binding */ LookupError),
/* harmony export */   lookupProduct: () => (/* binding */ lookupProduct),
/* harmony export */   renderLookupText: () => (/* binding */ renderLookupText)
/* harmony export */ });
/* harmony import */ var _data_bundle_js__WEBPACK_IMPORTED_MODULE_0__ = __webpack_require__(60849);
/* harmony import */ var _data_source_js__WEBPACK_IMPORTED_MODULE_1__ = __webpack_require__(61408);
/* harmony import */ var _index_build_js__WEBPACK_IMPORTED_MODULE_2__ = __webpack_require__(45527);
/* harmony import */ var _purl_alias_js__WEBPACK_IMPORTED_MODULE_3__ = __webpack_require__(66915);
/* harmony import */ var _purl_js__WEBPACK_IMPORTED_MODULE_4__ = __webpack_require__(15345);
/* harmony import */ var _product_name_js__WEBPACK_IMPORTED_MODULE_5__ = __webpack_require__(28805);
/* harmony import */ var _required_js__WEBPACK_IMPORTED_MODULE_6__ = __webpack_require__(48253);
/* harmony import */ var _registry_js__WEBPACK_IMPORTED_MODULE_7__ = __webpack_require__(58511);
/* harmony import */ var _vers_compile_js__WEBPACK_IMPORTED_MODULE_8__ = __webpack_require__(73760);
/* harmony import */ var _vers_js__WEBPACK_IMPORTED_MODULE_9__ = __webpack_require__(70910);
var __webpack_async_dependencies__ = __webpack_handle_async_dependencies__([_data_source_js__WEBPACK_IMPORTED_MODULE_1__]);
_data_source_js__WEBPACK_IMPORTED_MODULE_1__ = (__webpack_async_dependencies__.then ? (await __webpack_async_dependencies__)() : __webpack_async_dependencies__)[0];
/* @ts-self-types="./lookup.d.ts" */
var p=Object.defineProperty;var s=(e,t)=>p(e,"name",{value:t,configurable:!0});const LOOKUP_SCHEMA_VERSION="ebb.lookup.v1";class LookupError extends Error{static{s(this,"LookupError")}constructor(t){super(t),this.name="LookupError"}}let u;function S(){return u??=(async()=>{const e=[];for(const n of _data_bundle_js__WEBPACK_IMPORTED_MODULE_0__/* .BUNDLED_ECOSYSTEMS */ .pO){const o=(0,_registry_js__WEBPACK_IMPORTED_MODULE_7__/* .validateRegistryV2 */ .mG)(await (0,_data_source_js__WEBPACK_IMPORTED_MODULE_1__/* .loadDataFile */ .Fn)(`registry/${n}.json`)).rules;(0,_vers_compile_js__WEBPACK_IMPORTED_MODULE_8__/* .compileRulesVers */ .zo)(o),e.push(...o)}const t=(0,_product_name_js__WEBPACK_IMPORTED_MODULE_5__/* .productsFromRules */ .Ir)(e);return{rules:e,rulesByIdentity:(0,_index_build_js__WEBPACK_IMPORTED_MODULE_2__/* .buildPurlIndex */ .E6)(e),products:t,productsByIdentity:(0,_index_build_js__WEBPACK_IMPORTED_MODULE_2__/* .buildProductPurlIndex */ .Lh)(t)}})(),u}s(S,"loadLookupData");function U(e,t){let n=Array.from({length:t.length+1},(o,d)=>d);for(let o=1;o<=e.length;o+=1){const d=[o];for(let r=1;r<=t.length;r+=1)d[r]=Math.min((0,_required_js__WEBPACK_IMPORTED_MODULE_6__/* .required */ .m)(n[r],"the row above")+1,(0,_required_js__WEBPACK_IMPORTED_MODULE_6__/* .required */ .m)(d[r-1],"the cell to the left")+1,(0,_required_js__WEBPACK_IMPORTED_MODULE_6__/* .required */ .m)(n[r-1],"the diagonal cell")+(e[o-1]===t[r-1]?0:1));n=d}return (0,_required_js__WEBPACK_IMPORTED_MODULE_6__/* .required */ .m)(n[t.length],"the final distance")}s(U,"editDistance");function F(e,t){return t.map(n=>({product:n,distance:Math.min(...[...n.aliases].map(o=>U(e,o)))})).sort((n,o)=>n.distance-o.distance||n.product.id.localeCompare(o.product.id))}s(F,"nearestProduct");function N(e,t){let n;try{const d=(0,_purl_js__WEBPACK_IMPORTED_MODULE_4__/* .parsePurl */ .$l)((0,_purl_js__WEBPACK_IMPORTED_MODULE_4__/* .normalizePurl */ .P9)(e));n=(0,_purl_js__WEBPACK_IMPORTED_MODULE_4__/* .purlIdentity */ .we)(d.type==="githubactions"?{...d,type:"github"}:d)}catch{throw new LookupError(`Invalid package URL "${e}".`)}const o=t.get(n)??t.get((0,_purl_alias_js__WEBPACK_IMPORTED_MODULE_3__/* .genericRuleAlias */ .I)(n)??n);if(!o)throw new LookupError(`Unknown product "${e}". Ebb has no lifecycle rules for this package URL.`);return o}s(N,"resolvePurl");function O(e,t){if(e.toLowerCase().startsWith("pkg:"))return N(e,t.productsByIdentity);const n=(0,_product_name_js__WEBPACK_IMPORTED_MODULE_5__/* .rankProductsForName */ .Ns)(e,t.products);if(n.length===0){const o=(0,_product_name_js__WEBPACK_IMPORTED_MODULE_5__/* .productNameQuery */ .Dp)(e),d=[...new Set(F(o===""?(0,_product_name_js__WEBPACK_IMPORTED_MODULE_5__/* .normalizeProductKey */ .U4)(e):o,t.products).slice(0,3).map(({product:r})=>r.name))];throw new LookupError(`Unknown product "${e}". Did you mean ${d.map(r=>`"${r}"`).join(", ")}?`)}return (0,_required_js__WEBPACK_IMPORTED_MODULE_6__/* .required */ .m)(n[0],"the widest matching product")}s(O,"resolveProduct");function M(e){return/^\d+$/.test(e)?[e,`${e}.0.0`]:[e]}s(M,"versionCandidates");function _(e,t){const n=(0,_vers_compile_js__WEBPACK_IMPORTED_MODULE_8__/* .getCompiledVers */ .aD)(e);return M(t).some(o=>{try{return (0,_vers_js__WEBPACK_IMPORTED_MODULE_9__/* .versContains */ .K$)(n,o)}catch{return!1}})}s(_,"matchesVersion");const j=s((e,t)=>(e.deadline===void 0?1:0)-(t.deadline===void 0?1:0)||(e.deadline??"").localeCompare(t.deadline??"")||e.ruleId.localeCompare(t.ruleId),"deadlineOrder");function q(e,t){const n=t===void 0?e.deadline:(0,_registry_js__WEBPACK_IMPORTED_MODULE_7__/* .deadlineForVersion */ .yk)(e,t);return{ruleId:e.id,ecosystem:e.ecosystem,event:e.event,severity:e.severity,title:e.title,summary:e.summary,...n===void 0?{}:{deadline:n},...e.replacement===void 0?{}:{replacement:e.replacement},affectedVersions:e.vers,sources:e.sources}}s(q,"toFinding");async function lookupProduct(e,t){const n=await S(),o=O(e,n),d=o.rules.filter(_registry_js__WEBPACK_IMPORTED_MODULE_7__/* .isComponentRule */ .W$).filter(i=>t===void 0||_(i,t)).map(i=>q(i,t)).sort(j),r=_registry_js__WEBPACK_IMPORTED_MODULE_7__/* .lifecycleEventPrecedence */ .rD.map(i=>d.find(l=>l.event===i)).find(i=>i!==void 0),a=d.filter(i=>i.deadline!==void 0&&(i.event!=="end-of-active-support"||r?.event===i.event)).map(i=>(0,_required_js__WEBPACK_IMPORTED_MODULE_6__/* .required */ .m)(i.deadline,"the finding deadline"));return{schemaVersion:LOOKUP_SCHEMA_VERSION,query:{name:e,...t===void 0?{}:{version:t}},product:{id:o.id,purl:o.purl,name:o.name,ecosystems:o.ecosystems},...t===void 0?{}:{version:t},status:r?.event??"supported",...a.length===0?{}:{deadline:a.sort()[0]},...r?.replacement===void 0?{}:{replacement:r.replacement},findings:d}}s(lookupProduct,"lookupProduct");function renderLookupText(e){const t=[`${e.product.name}${e.version===void 0?"":` ${e.version}`} — ${e.status}`];e.deadline!==void 0&&t.push(`Ended: ${e.deadline}`),e.replacement!==void 0&&t.push(`Replacement: ${e.replacement}`),e.findings.length===0&&t.push("No lifecycle rule matches this version.");for(const n of e.findings){t.push(`- ${n.event}${n.deadline===void 0?"":` ${n.deadline}`}: ${n.title} (${n.severity})`);for(const o of n.sources)t.push(`  ${o.title}: ${o.url}`)}return t.push(`Product: ${e.product.purl}`),t.join(`
`)}s(renderLookupText,"renderLookupText");

__webpack_async_result__();
} catch(e) { __webpack_async_result__(e); } });

/***/ })

};
