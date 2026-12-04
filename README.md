# Module-lattice polynomial encoding for Makoto

This Apache-2.0 Kamotsu package packs and unpacks 256 coefficients using little-endian bit order. Call `polynomial_encoding::encode` or `decode` for widths 1 through 16 and a caller-selected byte offset. Each operation uses exactly 32 times the bit width in bytes. Encoding checks that all inputs fit before changing the destination. Raw decoding preserves all transmitted bits so a public-key reader can reject a noncanonical coefficient.

For a field decode, `decode12_mod_q` implements FIPS 203’s 12-bit reduction modulo 3329. The ML-KEM consumer chooses raw or field decoding according to the protocol step.

Run `kamotsu --package . test --native` for bounds, field representatives and bit order. Run `python3 conformance/compare.py --kamotsu /absolute/path/to/kamotsu` for the checked-native comparison with Rust module-lattice 0.2.3. It checks the full encoding and decoded coefficients at all 16 widths, using the 3329 field for widths below 16 and the wider 8380417 field at width 16. Coverage is limited to the polynomial encodings used here.
