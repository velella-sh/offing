import sqlite3

sqlite3.version # reported: reference of sqlite3.version
sqlite3.version_info # reported: reference of sqlite3.version_info
sqlite3.other(arg) # not reported: another name
note = "sqlite3.version is removed" # not reported: a string
