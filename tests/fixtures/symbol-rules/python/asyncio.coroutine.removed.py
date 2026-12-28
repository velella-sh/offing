import asyncio
import asyncio.coroutines

asyncio.coroutine # reported: reference of asyncio.coroutine
asyncio.coroutines.coroutine # reported: reference of asyncio.coroutines.coroutine
asyncio.coroutines.CoroWrapper # reported: reference of asyncio.coroutines.CoroWrapper
asyncio.other(arg) # not reported: another name
note = "asyncio.coroutine is removed" # not reported: a string
