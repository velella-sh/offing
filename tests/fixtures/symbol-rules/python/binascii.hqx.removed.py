import binascii

binascii.a2b_hqx(arg) # reported: call of binascii.a2b_hqx
binascii.b2a_hqx(arg) # reported: call of binascii.b2a_hqx
binascii.rlecode_hqx(arg) # reported: call of binascii.rlecode_hqx
binascii.rldecode_hqx(arg) # reported: call of binascii.rldecode_hqx
binascii.other(arg) # not reported: another name
note = "binascii.a2b_hqx is removed" # not reported: a string
