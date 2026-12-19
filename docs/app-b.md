# Appendix B. Transition-region checks for linear-phase FIR designs

A tabulated transition value describes a design convention; it is not a guarantee for an arbitrary length, window or coefficient representation. Record whether frequency is specified in Hz, cycles/sample or radians/sample, and whether the output measures amplitude or power.

## Checking a candidate filter

For an odd-length symmetric impulse response, pair mirrored taps or evaluate its complex frequency response directly. As a concrete example, taps [1, 2, 1]/4 yield full DC gain, a Nyquist null and a group delay of one sample away from zeros.

## Using tables responsibly

Start from published design data, then sample the resulting response across passband, transition and stopband. Look for interior extrema and repeat after rounding coefficients. The publisher's transition data are not reproduced here.

**Q:** Can two symmetric filters with the same order meet different attenuation constraints? **A:** Yes. Symmetry sets the phase form; magnitude depends on tap values.
