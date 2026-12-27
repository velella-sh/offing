import gettext

gettext.lgettext(arg) # reported: call of gettext.lgettext
gettext.ldgettext(arg) # reported: call of gettext.ldgettext
gettext.lngettext(arg) # reported: call of gettext.lngettext
gettext.ldngettext(arg) # reported: call of gettext.ldngettext
gettext.bind_textdomain_codeset(arg) # reported: call of gettext.bind_textdomain_codeset
gettext.translation(codeset=value) # reported: option of gettext.translation
gettext.translation() # not reported: without the option
gettext.install(codeset=value) # reported: option of gettext.install
gettext.install() # not reported: without the option
gettext.other(arg) # not reported: another name
note = "gettext.lgettext is removed" # not reported: a string
