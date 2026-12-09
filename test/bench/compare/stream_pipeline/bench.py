# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def main():
    n = 50000
    take_n = 3000
    t0 = time.perf_counter_ns()
    xs = []
    i = 0
    while i < n:
        xs.append(i)
        i = i + 1
    total = 0
    count = 0
    for v in (x * x for x in xs if x % 3 == 0):
        total = total + v
        count = count + 1
        if count >= take_n:
            break
    us = (time.perf_counter_ns() - t0) // 1000
    print("stream_pipeline")
    print(n)
    print(take_n)
    print(total)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
