const async_hooks = require("async_hooks");

async_hooks.runInAsyncIdScope(arg); // reported: call of async_hooks.runInAsyncIdScope
async_hooks.other(arg); // not reported: another name
const note = "async_hooks.runInAsyncIdScope is removed"; // not reported: a string
