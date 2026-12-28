const util = require("util");

util.types.isWebAssemblyCompiledModule(arg); // reported: call of util.types.isWebAssemblyCompiledModule
util.other(arg); // not reported: another name
const note = "util.types.isWebAssemblyCompiledModule is removed"; // not reported: a string
