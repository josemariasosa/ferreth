import unittest

from opcodes import compiler_listing, decode


class OpcodeTests(unittest.TestCase):
    def test_all_push_widths_skip_opcode_like_operands(self):
        for width in range(1, 33):
            with self.subTest(width=width):
                operand = (bytes.fromhex("005f607ffeab") * 6)[:width]
                instructions = list(decode(bytes([0x5F + width]) + operand + b"\x01"))
                self.assertEqual([i.mnemonic for i in instructions], [f"PUSH{width}", "ADD"])
                self.assertEqual([i.offset for i in instructions], [0, 1 + width])
                self.assertEqual(instructions[0].immediate, operand)
                self.assertEqual(instructions[0].length, 1 + width)

    def test_push0_and_linear_sweep_after_stop(self):
        instructions = list(decode(bytes.fromhex("5f005e5ffeab")))
        self.assertEqual([i.mnemonic for i in instructions],
                         ["PUSH0", "STOP", "MCOPY", "PUSH0", "INVALID", "UNDEFINED"])
        self.assertTrue(all(i.length == 1 and not i.immediate for i in instructions))

    def test_truncated_push_reports_nominal_and_actual_lengths(self):
        instruction, = decode(bytes.fromhex("62005f"))
        self.assertEqual(instruction.immediate, bytes.fromhex("005f"))
        self.assertEqual((instruction.length, instruction.available_length), (4, 3))
        self.assertEqual(instruction.immediate_value, 0x005F00)

    def test_compiler_listing_normalizes_push_operands_and_keccak(self):
        code = bytes.fromhex("6100015f20fe")
        self.assertEqual([i.compiler_form for i in decode(code)],
                         list(compiler_listing("PUSH2 0x1 PUSH0 KECCAK256 INVALID ")))


if __name__ == "__main__":
    unittest.main()
