# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def main():
    base = "  Xin chào,  thế giới!  Tiếng Việt có dấu: ă â đ ê ô ơ ư.  "
    rounds = 2000
    t0 = time.perf_counter_ns()
    checksum = 0
    last_len = 0
    i = 0
    while i < rounds:
        t = base.strip()
        parts = t.split(" ")
        joined = "-".join(parts)
        replaced = joined.replace("ế", "e")
        replaced2 = replaced.replace("ă", "a")
        cc = len(replaced2)
        checksum = checksum + cc
        last_len = len(joined)
        i = i + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("str_transform")
    print(rounds)
    print(last_len)
    print(checksum)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
