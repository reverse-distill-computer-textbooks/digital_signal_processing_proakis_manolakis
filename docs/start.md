# Start here

Start with the problem your samples must solve: measure a frequency, keep a signal band, or convert a rate without aliases. Then select a representation and write a simple reference calculation you can compare with the optimized implementation. This guide is for the **2007 fourth edition**, not the 1988 introductory predecessor.

![Reference and optimized DSP paths meet at a comparison](../diagrams/reference-path.svg)

## FFT lab

[Python FFT](../examples/fft.py) · [Rust FFT](../examples/fft.rs). Compare a radix-2 butterfly implementation with the direct DFT on deterministic complex fixtures. The tolerance allows floating-point roundoff, not exponent sign or index mistakes.

## Resampling lab

[Python resampler](../examples/resample.py) · [Rust resampler](../examples/resample.rs). Compare polyphase computation against explicit zero insertion, convolution and downsampling at rational rates. State the boundary treatment and retain the FIR tail before testing.

[Run both labs](../examples/README.md) · [See the edition and coverage](references.md) · [Chapter index](../CHAPTERS.md)
