import unittest

unittest._TextTestResult # reported: reference of unittest._TextTestResult
unittest.other(arg) # not reported: another name
note = "unittest._TextTestResult is removed" # not reported: a string
