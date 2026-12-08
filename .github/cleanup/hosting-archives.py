import json, pathlib, subprocess, sys, threading, urllib.request, urllib.error
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from functools import partial

root = pathlib.Path(sys.argv[1]).resolve()
site = root / "thythet"
review = json.loads(pathlib.Path(".github/cleanup/phase12-domain-review.json").read_text())
paths = [x["path"] for x in review["files"] if x["review"].startswith("historical")]
assert len(paths) == len(set(paths)) == 130
tracked = set(subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0"))
assert all(p in tracked and pathlib.Path(p).is_file() for p in paths), "Archive source lost"
server = ThreadingHTTPServer(("127.0.0.1", 0), partial(SimpleHTTPRequestHandler, directory=str(root)))
threading.Thread(target=server.serve_forever, daemon=True).start()
def status(p):
    url = "http://127.0.0.1:%d/thythet/%s" % (server.server_port, urllib.parse.quote(p))
    try:
        with urllib.request.urlopen(url, timeout=5) as response:
            return response.status
    except urllib.error.HTTPError as error:
        return error.code
try:
    results = [{"path": p, "sourcePreserved": True, "published": (site / p).exists(), "status": status(p)} for p in paths]
    controls = [{"path": p, "status": status(p)} for p in ["index.html", "tahoe84/index.html", "bibleapp/web/index.html", "posts/index.html", "qt/index.html", "powerslidesuper/"]]
    report = {"archives": results, "controls": controls}
    pathlib.Path("hosting-archive-report.json").write_text(json.dumps(report, indent=2))
    print("ARCHIVE_CERTIFICATION", sum(not x["published"] and x["status"] == 404 for x in results), "/", len(results), "controls", controls)
    assert all(not x["published"] and x["status"] == 404 for x in results), "Archive published"
    assert all(x["status"] == 200 for x in controls), "Active route missing"
finally:
    server.shutdown()
