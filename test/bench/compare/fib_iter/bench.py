# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def main():
    modu = 1000000007
    n = 200000
    t0 = time.perf_counter_ns()
    a = 0
    b = 1
    checksum = 0
    i = 0
    while i < n:
        t = (a + b) % modu
        a = b
        b = t
        if i % 10000 == 0:
            checksum = (checksum + a) % modu
        i = i + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("fib_iter")
    print(n)
    print(a)
    print(checksum)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
