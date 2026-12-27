import asyncio

asyncio.AbstractChildWatcher # reported: reference of asyncio.AbstractChildWatcher
asyncio.FastChildWatcher # reported: reference of asyncio.FastChildWatcher
asyncio.MultiLoopChildWatcher # reported: reference of asyncio.MultiLoopChildWatcher
asyncio.PidfdChildWatcher # reported: reference of asyncio.PidfdChildWatcher
asyncio.SafeChildWatcher # reported: reference of asyncio.SafeChildWatcher
asyncio.ThreadedChildWatcher # reported: reference of asyncio.ThreadedChildWatcher
asyncio.get_child_watcher(arg) # reported: call of asyncio.get_child_watcher
asyncio.set_child_watcher(arg) # reported: call of asyncio.set_child_watcher
asyncio.other(arg) # not reported: another name
note = "asyncio.AbstractChildWatcher is removed" # not reported: a string
