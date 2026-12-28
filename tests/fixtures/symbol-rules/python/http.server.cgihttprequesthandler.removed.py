import http.server

http.server.CGIHTTPRequestHandler # reported: reference of http.server.CGIHTTPRequestHandler
http.server.other(arg) # not reported: another name
note = "http.server.CGIHTTPRequestHandler is removed" # not reported: a string
