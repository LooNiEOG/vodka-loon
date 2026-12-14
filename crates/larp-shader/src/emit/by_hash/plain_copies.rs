// V4.5 RT local shadow atlas conversion.
//
// Convert the original console encoding:
// (min(3, k) << 6) | round(63 * sqrt(v))
//
// Into linear visibility encoding:
// (round(63 * v) << 2) | min(3, k)
//
// Apply the conversion to both history (+0x140)
// and lighting (+0x160) atlas stores.
//
// This is intended to maintain consistent visibility
// encoding across translated and replacement shaders.

&[
    (0xe6ac855a4cddb16d, &[0x70a8, 0x70b0, 0x70bc, 0x70c4]),
    (0xeb9a057a81d18c42, &[0x6404, 0x6410]),
]
