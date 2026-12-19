"""Unnormalized forward DFT, with negative phase."""
from cmath import exp
from math import tau

def fft(x):
    n = len(x)
    if not n or n & (n-1):
        raise ValueError("length must be a positive power of two")
    if n == 1:
        return list(x)
    a, b = fft(x[::2]), fft(x[1::2])
    t = [v * exp(-1j*tau*k/n) for k,v in enumerate(b)]
    return [u+v for u,v in zip(a,t)] + [u-v for u,v in zip(a,t)]

def main():
    cases = 0
    for n in (1,2,4,8,16,32,64):
        for seed in range(32):
            x = [complex((k*k+seed*k+3*seed)%19-9, (k*seed+k+2*seed)%13-6) for k in range(n)]
            d = [sum(v*exp(-1j*tau*j*k/n) for j,v in enumerate(x)) for k in range(n)]
            assert all(abs(a-b) < 1e-8 for a,b in zip(fft(x),d))
            cases += 1
    print(f"FFT oracle matches: {cases}")

if __name__ == "__main__":
    main()
