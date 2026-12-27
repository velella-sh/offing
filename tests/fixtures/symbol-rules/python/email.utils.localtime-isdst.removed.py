import email.utils

email.utils.localtime(isdst=value) # reported: option of email.utils.localtime
email.utils.localtime() # not reported: without the option
email.utils.other(arg) # not reported: another name
note = "email.utils.localtime is removed" # not reported: a string
