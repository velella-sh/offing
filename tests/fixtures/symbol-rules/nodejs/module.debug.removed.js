const module = require("module");

module._debug(arg); // reported: call of module._debug
module.other(arg); // not reported: another name
const note = "module._debug is removed"; // not reported: a string
