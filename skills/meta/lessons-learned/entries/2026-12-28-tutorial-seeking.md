# Test chapter seeking with range requests

The browser could load the poster and duration through Python’s basic static server, but seeking to a late chapter stalled. Use a server supporting HTTP byte ranges such as `npx http-server site -c-1`. Check for HTTP 206 on a range request and verify that the playback time advances after clicking a chapter.
