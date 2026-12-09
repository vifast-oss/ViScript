# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def main():
    n = 30000
    t0 = time.perf_counter_ns()
    is_prime = []
    i = 0
    while i <= n:
        is_prime.append(True)
        i = i + 1
    is_prime[0] = False
    is_prime[1] = False
    p = 2
    while p * p <= n:
        if is_prime[p]:
            j = p * p
            while j <= n:
                is_prime[j] = False
                j = j + p
        p = p + 1
    count = 0
    checksum = 0
    i = 2
    while i <= n:
        if is_prime[i]:
            count = count + 1
            checksum = (checksum + i) % 1000000007
        i = i + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("sieve")
    print(n)
    print(count)
    print(checksum)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
