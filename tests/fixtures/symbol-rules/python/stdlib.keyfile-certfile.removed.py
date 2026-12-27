import ftplib
import imaplib
import poplib
import smtplib
import http.client

ftplib.FTP_TLS(keyfile=value) # reported: option of ftplib.FTP_TLS
ftplib.FTP_TLS() # not reported: without the option
ftplib.FTP_TLS(certfile=value) # reported: option of ftplib.FTP_TLS
imaplib.IMAP4_SSL(keyfile=value) # reported: option of imaplib.IMAP4_SSL
imaplib.IMAP4_SSL() # not reported: without the option
imaplib.IMAP4_SSL(certfile=value) # reported: option of imaplib.IMAP4_SSL
poplib.POP3_SSL(keyfile=value) # reported: option of poplib.POP3_SSL
poplib.POP3_SSL() # not reported: without the option
poplib.POP3_SSL(certfile=value) # reported: option of poplib.POP3_SSL
smtplib.SMTP_SSL(keyfile=value) # reported: option of smtplib.SMTP_SSL
smtplib.SMTP_SSL() # not reported: without the option
smtplib.SMTP_SSL(certfile=value) # reported: option of smtplib.SMTP_SSL
http.client.HTTPSConnection(key_file=value) # reported: option of http.client.HTTPSConnection
http.client.HTTPSConnection() # not reported: without the option
http.client.HTTPSConnection(cert_file=value) # reported: option of http.client.HTTPSConnection
http.client.HTTPSConnection(check_hostname=value) # reported: option of http.client.HTTPSConnection
ftplib.other(arg) # not reported: another name
note = "ftplib.FTP_TLS is removed" # not reported: a string
