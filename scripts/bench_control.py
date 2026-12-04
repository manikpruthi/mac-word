"""Authenticated client shared by the local benchmark scripts."""
import json
import socket


def send(port, key, method, params=None):
    def exchange(stream, request):
        stream.write(json.dumps(request) + "\n")
        stream.flush()
        line = stream.readline()
        if not line:
            raise ConnectionError("control channel closed")
        return json.loads(line)

    with socket.create_connection(("127.0.0.1", port), timeout=60) as sock, sock.makefile("rw") as stream:
        auth = exchange(stream, {"id": 1, "method": "auth", "params": {"token": key}})
        if not auth.get("ok"):
            raise PermissionError("benchmark control authentication failed")
        reply = exchange(stream, {"id": 2, "method": method, "params": params or {}})
    if not reply.get("ok"):
        raise RuntimeError(f"{method}: {reply.get('error', 'request failed')}")
    return reply["result"]


def stop(proc):
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except TimeoutExpired:
            proc.kill()
            proc.wait()


from subprocess import TimeoutExpired
