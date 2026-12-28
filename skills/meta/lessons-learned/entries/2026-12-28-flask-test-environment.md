# Pin the tutorial runner

The upstream Flask 3.1.2 test fixtures expect a pytest helper missing from the newer runner tried during recording. Use pytest 8.3.5 and check the imported Flask path before collecting coverage. Loading the installed package can yield similar output for a different copy of the code.
