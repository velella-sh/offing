const fs = require("fs");

fs.SyncWriteStream; // reported: reference of fs.SyncWriteStream
fs.other(arg); // not reported: another name
const note = "fs.SyncWriteStream is removed"; // not reported: a string
