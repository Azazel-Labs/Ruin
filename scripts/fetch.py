"""What the other scripts ask of another site, such as crates.io, so that a dropped connection doesn't fail a check."""
import http.client, sys, time, urllib.error, urllib.request

# Seconds to wait before each further try.
WAITS = (2, 10, 30)


def fetch(url, agent, timeout=30, waits=WAITS):
    """The bytes at `url`, asked for again when the connection drops or the site has trouble of its own. What the site
    refuses, such as a page it doesn't have, raises its `HTTPError` at once."""
    for wait in (*waits, None):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": agent}), timeout=timeout) as r:
                return r.read()
        except (OSError, http.client.HTTPException) as e:
            if wait is None or isinstance(e, urllib.error.HTTPError) and e.code != 429 and e.code < 500:
                raise
            print(f"{url}: {e}. Trying again in {wait} s", file=sys.stderr, flush=True)
            time.sleep(wait)
