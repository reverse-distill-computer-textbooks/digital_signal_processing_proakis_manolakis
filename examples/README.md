# DSP labs

These paired models require Python 3 and a stable Rust compiler; neither implementation uses third-party packages. From this directory:

```sh
set -e
for lab in fft resample; do
  python3 "$lab.py" > "/tmp/dsp-$lab-python"
  rustc --edition=2021 -D warnings "$lab.rs" -o "/tmp/dsp-$lab"
  "/tmp/dsp-$lab" > "/tmp/dsp-$lab-rust"
  diff -u "/tmp/dsp-$lab-python" "/tmp/dsp-$lab-rust"
done
```

The FFT splits the input by parity, rotates the odd transform and returns natural-order bins. All 224 deterministic complex fixtures are compared to the direct summation, using absolute error below 1e-8.

The resampler groups the FIR taps by residue modulo the upsampling factor. At output instant `t` only taps with index congruent to `t mod up` can meet a nonzero expanded input. It retains the causal convolution's full tail and starts decimation at index zero. All 4,752 small integer fixtures are checked exactly against explicit zero insertion and full convolution. This is a structure test, not a filter-design prescription: a real audio converter needs a properly chosen low-pass response, gain, and delay policy.
