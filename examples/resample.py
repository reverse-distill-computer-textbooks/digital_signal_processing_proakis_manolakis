"""Integer upsample–FIR–downsample with a full zero-padded filter tail."""
def phases(x, h, up, down):
    if not x or not h or up < 1 or down < 1:
        raise ValueError("nonempty input/filter and positive factors required")
    banks = [h[q::up] for q in range(up)]
    y = []
    for t in range(0, (len(x)-1)*up+len(h), down):
        slot, phase = divmod(t, up)
        y.append(sum(c*x[slot-i] for i,c in enumerate(banks[phase]) if 0 <= slot-i < len(x)))
    return y

def oracle(x,h,up,down):
    z = [0]*((len(x)-1)*up+1)
    z[::up] = x
    y = [0]*(len(z)+len(h)-1)
    for i,v in enumerate(z):
        for j,c in enumerate(h):
            y[i+j] += v*c
    return y[::down]

def main():
    cases = 0
    for up in range(1,7):
        for down in range(1,7):
            for n in range(1,13):
                for m in range(1,12):
                    x = [(j*j+3*n+up)%11-5 for j in range(n)]
                    h = [(j*j+3*m+down)%7-3 for j in range(m)]
                    assert phases(x,h,up,down) == oracle(x,h,up,down)
                    cases += 1
    print(f"Resampler oracle matches: {cases}")

if __name__ == "__main__":
    main()
