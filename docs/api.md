# API Documentation

This hopes to document all API Interactions that are available in YAMS.
All times are unixtime

## Nodes - `/api/nodes`

Returns a JSON string of all nodes.
Well not all nodes. If we haven't heard from them in `n` months, they won't show up here.
That said, the below individual query should still work.

## Node - `/api/nodes/<nodeid>`

Returns all information about a singular node

## Messages - `/api/messages`

By default, it returns the first message seen, up to message 500.

If you want more than that.... you use the cursor.

`/api/messages?after=500`
This returns 500 more messages, starting from message 501.
