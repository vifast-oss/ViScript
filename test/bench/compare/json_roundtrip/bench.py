# SPDX-License-Identifier: MIT OR Apache-2.0
import json
import sys
import time


def main():
    rounds = 200
    items = 20
    t0 = time.perf_counter_ns()
    checksum = 0
    last_len = 0
    r = 0
    while r < rounds:
        xs = []
        i = 0
        while i < items:
            obj_id = r * items + i
            xs.append({"id": obj_id, "v": (obj_id * 7) % 100, "w": (obj_id * 3) % 50})
            i = i + 1
        s = json.dumps(xs, separators=(",", ":"))
        v = json.loads(s)
        s2 = json.dumps(v, separators=(",", ":"))
        last_len = len(s2)
        checksum = (checksum + last_len) % 1000000007
        r = r + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("json_roundtrip")
    print(rounds)
    print(items)
    print(last_len)
    print(checksum)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
