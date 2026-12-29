import urllib.request

urllib.request.URLopener # reported: reference of urllib.request.URLopener
urllib.request.FancyURLopener # reported: reference of urllib.request.FancyURLopener
urllib.request.other(arg) # not reported: another name
note = "urllib.request.URLopener is removed" # not reported: a string
