import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import prepare_compact_decoder as builder
import run_pi_compact_pilot as pilot


class CompactPilotTests(unittest.TestCase):
    def test_runtime_guard_detects_changed_decoder_library(self):
        with tempfile.TemporaryDirectory() as tmp:
            server = Path(tmp) / 'llama-server'
            library = Path(tmp) / 'libllama-common.so'
            server.write_bytes(b'test executable'); library.write_bytes(b'tested decoder')
            report = {'status': 'passed', 'server': str(server),
                      'server_sha256': pilot.digest(server),
                      'runtime_files_sha256': {p.name: pilot.digest(p) for p in [server, library]}}
            self.assertEqual(pilot.verify_runtime(report), server)
            library.write_bytes(b'changed decoder')
            with self.assertRaisesRegex(ValueError, 'library differs'):
                pilot.verify_runtime(report)

    def test_formatting_check_retains_whitespace_inside_escaped_strings(self):
        for text in ['{"text":"spaces stay"}', '{"text":"quote: \\\" then space"}',
                     '{"text":"tab\\tand\\nnewline"}', '{"text":"CO₂ \\\\ slash"}']:
            self.assertFalse(pilot.formatting_whitespace(text), text)
        for text in [' {"x":1}', '{"x": 1}', '{\n"x":1}', '{"x":1}\t']:
            self.assertTrue(pilot.formatting_whitespace(text), text)

    def test_unknown_source_or_revision_is_never_overwritten(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp)
            path = source / builder.SOURCE_FILE
            path.parent.mkdir(parents=True)
            path.write_text('operator-owned changes')
            hashes = {'base_commit_prefix': 'expected', 'original_source_sha256': 'base',
                      'patched_source_sha256': 'patched'}
            for outputs in [['wrong-revision\n'], ['expected-revision\n', 'other.cpp\n'],
                            ['expected-revision\n', builder.SOURCE_FILE + '\n']]:
                with self.subTest(outputs=outputs), \
                     patch.object(builder.subprocess, 'check_output', side_effect=outputs), \
                     patch.object(builder.subprocess, 'run') as mutate, \
                     self.assertRaises(ValueError):
                    builder.prepare_source(source, hashes)
                mutate.assert_not_called()
                self.assertEqual(path.read_text(), 'operator-owned changes')

    def test_already_patched_source_is_idempotent(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp); path = source / builder.SOURCE_FILE
            path.parent.mkdir(parents=True); path.write_text('verified patch')
            hashes = {'base_commit_prefix': 'expected', 'original_source_sha256': 'base',
                      'patched_source_sha256': builder.digest(path)}
            with patch.object(builder.subprocess, 'check_output', side_effect=['expected-revision\n', builder.SOURCE_FILE]), \
                 patch.object(builder.subprocess, 'run') as mutate:
                self.assertEqual(builder.prepare_source(source, hashes), 'expected-revision')
            mutate.assert_not_called()

    def test_native_schema_matches_actual_seven_field_adapter(self):
        import sys
        import adam_reasoner
        import llama_runtime
        from unittest.mock import MagicMock
        stdin = MagicMock()
        stdin.buffer = io.BytesIO(json.dumps({'context': {}, 'remaining_ms': 1000}).encode())
        with patch.object(sys, 'argv', ['adapter', 'qwen3:0.6b']), patch.object(sys, 'stdin', stdin), \
             patch.object(sys, 'stdout', io.StringIO()), \
             patch.object(llama_runtime, 'infer', return_value={'metadata': {}}) as infer:
            adam_reasoner.main(runtime='llama')
        expected = json.loads((builder.PACKAGE / 'tests/compact-decoder/schema.json').read_text())
        self.assertEqual(infer.call_args.args[1], expected)


if __name__ == '__main__':
    unittest.main()
