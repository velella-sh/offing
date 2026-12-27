const crypto = require("crypto");

crypto._toBuf(arg); // reported: call of crypto._toBuf
crypto.other(arg); // not reported: another name
const note = "crypto._toBuf is removed"; // not reported: a string
