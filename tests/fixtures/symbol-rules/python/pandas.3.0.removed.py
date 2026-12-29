import pandas

pandas.value_counts(arg) # reported: call of pandas.value_counts
pandas.read_gbq(arg) # reported: call of pandas.read_gbq
pandas.other(arg) # not reported: another name
note = "pandas.value_counts is removed" # not reported: a string
