import re

re.template(arg) # reported: call of re.template
re.TEMPLATE # reported: reference of re.TEMPLATE
re.T # reported: reference of re.T
re.other(arg) # not reported: another name
note = "re.template is removed" # not reported: a string
