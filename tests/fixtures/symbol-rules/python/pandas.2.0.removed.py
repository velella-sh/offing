import pandas
import pandas.api.types

pandas.Int64Index # reported: reference of pandas.Int64Index
pandas.UInt64Index # reported: reference of pandas.UInt64Index
pandas.Float64Index # reported: reference of pandas.Float64Index
pandas.api.types.is_categorical(arg) # reported: call of pandas.api.types.is_categorical
pandas.other(arg) # not reported: another name
note = "pandas.Int64Index is removed" # not reported: a string
