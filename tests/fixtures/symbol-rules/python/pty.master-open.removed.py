import pty

pty.master_open(arg) # reported: call of pty.master_open
pty.slave_open(arg) # reported: call of pty.slave_open
pty.other(arg) # not reported: another name
note = "pty.master_open is removed" # not reported: a string
