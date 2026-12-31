"""Batch calls preserve scalar bits and isolate row errors."""

import array
import ctypes
import math
import struct
import unittest

import pyrmathfftlog as fft


class BatchTests(unittest.TestCase):
    """Exercise buffers through the native batch exports."""

    def test_scalar_bits(self):
        for n in (0, 1, 63, 64, 65, 200):
            a = array.array("d", [2.5] * n)
            b = array.array("d", [0.25] * n)
            z = array.array("d", [0.0] * n)
            out = array.array("d", [0.0] * n)
            imag = array.array("d", [0.0] * n)
            calls = (
                (fft.reciprocal_center_batch, (a, b, out), fft.reciprocal_center(2.5, 0.25)),
                (fft.low_ringing_offset_batch, (z, z, b, z, out),
                 fft.low_ringing_offset(0.0, 0.0, 0.25, 0.0)),
            )
            for call, args, expected in calls:
                self.assertIsNone(call(*args))
                for value in out:
                    self.assertEqual(struct.pack("d", value), struct.pack("d", expected))
            self.assertIsNone(fft.ln_gamma_batch(a, b, out, imag))
            expected = fft.ln_gamma(complex(2.5, 0.25))
            for re, im in zip(out, imag):
                self.assertEqual(struct.pack("dd", re, im),
                                 struct.pack("dd", expected.real, expected.imag))

    def test_fault_and_strided_buffers(self):
        for bad in (math.nan, math.inf, 0.0):
            source = array.array("d", [2.0, bad, 4.0])
            target = array.array("d", [37.0] * 6)
            out = memoryview(target)[::2]
            fault = fft.reciprocal_center_batch(
                memoryview(source).toreadonly(), array.array("d", [0.0] * 3), out)
            assert fault is not None
            self.assertEqual(fault[0], 1)
            self.assertIsInstance(fault[1], fft.FftlogError)
            self.assertEqual(target[0], 0.5)
            self.assertTrue(math.isnan(target[2]))
            self.assertEqual(target[4], 0.25)
            self.assertEqual(target[1::2], array.array("d", [37.0] * 3))

    def test_length_and_output_errors_preserve_output(self):
        out = array.array("d", [37.0] * 3)
        with self.assertRaises(fft.FftlogError):
            fft.reciprocal_center_batch(array.array("d", [1.0]), out, out)
        self.assertEqual(out, array.array("d", [37.0] * 3))
        with self.assertRaises((TypeError, ValueError)):
            fft.reciprocal_center_batch(out, out, memoryview(out).toreadonly())

    def test_ctypes_and_shaped_buffers(self):
        source = (ctypes.c_double * 2)(2.0, 4.0)
        offset = memoryview(array.array("d", [0.0, 0.0])).cast("B").cast("d", (1, 2))
        out = (ctypes.c_double * 2)()
        self.assertIsNone(fft.reciprocal_center_batch(source, offset, out))
        self.assertEqual(list(out), [0.5, 0.25])

    def test_all_length_errors(self):
        for call, count in ((fft.ln_gamma_batch, 4),
                            (fft.reciprocal_center_batch, 3),
                            (fft.low_ringing_offset_batch, 5)):
            for index in range(count):
                args = [array.array("d", [37.0] * 3) for _ in range(count)]
                args[index] = array.array("d", [41.0] * 2)
                before = [arg.tobytes() for arg in args]
                with self.assertRaises(fft.FftlogError) as caught:
                    call(*args)
                self.assertEqual(caught.exception.kind, "length")
                self.assertEqual([arg.tobytes() for arg in args], before)

    def test_complex_and_offset_row_errors(self):
        for bad in (math.nan, math.inf, -1.0):
            re = array.array("d", [2.5, bad, bad, 2.5])
            im = array.array("d", [0.25] * 4)
            out = array.array("d", [37.0] * 4)
            imag = array.array("d", [41.0] * 4)
            fault = fft.ln_gamma_batch(re, im, out, imag)
            assert fault is not None
            self.assertEqual(fault[0], 1)
            self.assertTrue(math.isnan(out[1]) and math.isnan(imag[1]))
            self.assertTrue(math.isnan(out[2]) and math.isnan(imag[2]))
            self.assertEqual(out[0], out[3])
            self.assertEqual(imag[0], imag[3])
            zero = array.array("d", [0.0] * 4)
            step = array.array("d", [0.25, bad, bad, 0.25])
            fault = fft.low_ringing_offset_batch(zero, zero, step, zero, out)
            assert fault is not None
            self.assertEqual(fault[0], 1)
            self.assertTrue(math.isnan(out[1]) and math.isnan(out[2]))
            self.assertEqual(out[0], out[3])
