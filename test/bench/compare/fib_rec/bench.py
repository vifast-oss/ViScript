# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


def main():
    n = 28
    t0 = time.perf_counter_ns()
    r = fib(n)
    us = (time.perf_counter_ns() - t0) // 1000
    print("fib_rec")
    print(n)
    print(r)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
