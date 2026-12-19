# Appendix A. Random sequences for DSP experiments

Use established pseudorandom generators to create reproducible test inputs. Save seed, sample count, generator identity, and distribution parameters. A seed alone does not imply matching sequences across different language libraries.

## Signals to generate

Uniform samples test bounded input paths; approximately Gaussian noise is useful for many bench simulations but can generate rare extremes. For exact language parity, store a shared finite fixture and do not assume independently seeded generators agree.

## Verification

Compare empirical moments, autocorrelation, and PSD on multiple runs. A histogram close to the theoretical distribution cannot test temporal independence; for example, repeating every draw twice preserves its distribution but introduces correlation.

**Q:** Why keep the original seed after a failed randomized test? **A:** It preserves a counterexample, but the stable regression should also fix all generator and configuration details or preserve the resulting vector directly.
