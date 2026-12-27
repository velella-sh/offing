import smtpd

smtpd.MailmanProxy(arg) # reported: call of smtpd.MailmanProxy
smtpd.other(arg) # not reported: another name
note = "smtpd.MailmanProxy is removed" # not reported: a string
