import opcode

opcode.is_pseudo(arg) # reported: call of opcode.is_pseudo
opcode.MIN_PSEUDO_OPCODE # reported: reference of opcode.MIN_PSEUDO_OPCODE
opcode.MAX_PSEUDO_OPCODE # reported: reference of opcode.MAX_PSEUDO_OPCODE
opcode.ENABLE_SPECIALIZATION # reported: reference of opcode.ENABLE_SPECIALIZATION
opcode.other(arg) # not reported: another name
note = "opcode.is_pseudo is removed" # not reported: a string
