# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time

def main():
    n = 50000
    t0 = time.perf_counter_ns()
    s = ""
    i = 0
    while i < n:
        s = s + "a"
        i = i + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("str_concat")
    print(n)
    print(len(s))
    print(f"# time: {us} us", file=sys.stderr)

if __name__ == "__main__":
    main()
