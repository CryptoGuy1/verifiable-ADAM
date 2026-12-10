import hashlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch, MagicMock
import llama_runtime as r


class LlamaTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.path = Path(self.temp.name) / 'model.gguf'
        self.path.write_bytes(b'GGUF-test-model')
        env = patch.dict(os.environ, {'VERI_ADAM_GGUF': str(self.path)}, clear=True)
        env.start()
        self.addCleanup(env.stop)
        self.props = {'model_path': str(self.path), 'total_slots': 1,
                      'default_generation_settings': {'n_ctx': 4096}, 'build_info': 'test-only'}

    def api(self, path, payload=None, timeout=5):
        if path == '/health':
            return {'status': 'ok'}
        if path == '/props':
            return self.props
        if path == '/v1/models':
            return {'data': [{'id': 'qwen3:0.6b'}]}
        raise AssertionError(path)

    def test_prepare_records_actual_file_digest_and_runtime(self):
        with patch.object(r, 'request', side_effect=self.api):
            result = r.prepare('qwen3:0.6b')
        self.assertEqual(result['model_sha256'], hashlib.sha256(self.path.read_bytes()).hexdigest())
        self.assertEqual(result['server_build'], 'test-only')
        self.assertEqual(result['runtime'], 'llama.cpp')

    def test_wrong_checksum_path_alias_context_and_slot_count_refused(self):
        for change in [{'model_path': '/wrong/model.gguf'}, {'total_slots': 2},
                       {'default_generation_settings': {'n_ctx': 1024}}]:
            with self.subTest(change=change):
                original = self.props
                self.props = {**original, **change}
                with patch.object(r, 'request', side_effect=self.api), self.assertRaises(ValueError):
                    r.prepare('qwen3:0.6b')
                self.props = original
        with patch.object(r, 'request', side_effect=self.api):
            with self.assertRaisesRegex(ValueError, 'alias'):
                r.prepare('different-model')
            with patch.dict(os.environ, {'VERI_ADAM_MODEL_SHA256': '0'*64}):
                with self.assertRaisesRegex(ValueError, 'checksum'):
                    r.prepare('qwen3:0.6b')

    def test_missing_or_invalid_local_gguf_refused(self):
        with patch.dict(os.environ, {}, clear=True), self.assertRaisesRegex(ValueError, 'VERI_ADAM_GGUF'):
            r.identity('qwen3:0.6b')
        self.path.write_bytes(b'HTML')
        with patch.object(r, 'request', side_effect=self.api), self.assertRaisesRegex(ValueError, 'not GGUF'):
            r.prepare('qwen3:0.6b')

    def completion(self, reason='stop', model='qwen3:0.6b'):
        return {'model': model, 'choices': [{'finish_reason': reason, 'message': {'content': '{}'}}],
                'usage': {'completion_tokens': 2}}

    def test_inference_preserves_schema_messages_repairs_and_resource_bound(self):
        schema = {'type': 'object', 'required': ['classification']}
        messages = [{'role': 'user', 'content': 'private evidence'},
                    {'role': 'assistant', 'content': 'original failed response'}]
        with patch.object(r, 'identity', return_value=(self.path, self.props)), \
             patch.object(r, 'request', return_value=self.completion()) as req:
            result = r.infer('qwen3:0.6b', schema, messages, 1000, True)
        args, kwargs = req.call_args
        self.assertEqual(args[0], '/v1/chat/completions')
        self.assertEqual(args[1]['messages'], messages)
        self.assertEqual(args[1]['response_format']['json_schema']['schema'], schema)
        self.assertFalse(args[1]['chat_template_kwargs']['enable_thinking'])
        self.assertEqual(args[1]['max_tokens'], 512)
        self.assertLessEqual(kwargs['timeout'], 1)
        self.assertEqual(result['backend'], 'llama.cpp:qwen3:0.6b')
        self.assertTrue(result['metadata']['repair'])

    def test_timeout_truncation_and_wrong_model_cannot_be_successful_recommendations(self):
        for response in [self.completion('length'), self.completion(model='substitute'), {'choices': []}]:
            with patch.object(r, 'identity', return_value=(self.path, self.props)), \
                 patch.object(r, 'request', return_value=response), self.assertRaises(ValueError):
                r.infer('qwen3:0.6b', {}, [], 1000, False)
        with self.assertRaisesRegex(ValueError, 'budget'):
            r.infer('qwen3:0.6b', {}, [], 0, False)
        with patch.object(r, 'identity', side_effect=TimeoutError('unavailable')), self.assertRaises(TimeoutError):
            r.infer('qwen3:0.6b', {}, [], 10, False)

    def test_shared_adapter_keeps_seven_fields_and_authenticated_history_path(self):
        import adam_reasoner as adapter
        context = {"event_id": "synthetic-test", "fusion": {
            "fused_ppm": 820.0, "dispersion_ppm": 160.0,
            "weighted_sum": 820000000, "weight_sum": 1000000},
            "application_policy": {"event_budget_ms": 30000, "evidence_ttl_ms": 30000},
            "readings": [{"source_id": "sensor-a", "co2_ppm": 900}],
            "note": "CO₂ evidence: retain spaces, quotes \"and\"\nnewlines"}
        raw = {"context": context, "remaining_ms": 1000,
               "repair_of": "original invalid response"}
        stdin = MagicMock()
        stdin.buffer = io.BytesIO(json.dumps(raw).encode())
        with patch.object(adapter.sys, 'argv', ['adapter', 'qwen3:0.6b']), \
             patch.object(adapter.sys, 'stdin', stdin), \
             patch.object(adapter.sys, 'stdout', new_callable=io.StringIO) as out, \
             patch('history_store.retrieve', return_value=([{"source_event_id": "prior"}], {"records": []})) as retrieve, \
             patch.object(r, 'infer', return_value={"metadata": {}, "raw_response": "original model output"}) as infer:
            adapter.main(history_enabled=True, runtime='llama')
        retrieve.assert_called_once()
        model, schema, messages, budget, repair = infer.call_args.args
        self.assertEqual(set(schema['required']), {
            'classification', 'confidence', 'severity', 'reasoning',
            'recommended_action', 'contributing_factors', 'requires_human_review'})
        self.assertEqual(schema['properties']['reasoning']['maxLength'], 1200)
        self.assertEqual(schema['properties']['contributing_factors']['maxItems'], 8)
        self.assertEqual(model, 'qwen3:0.6b')
        expected_context = {**context, 'prior_resolved_events': [{"source_event_id": "prior"}],
                            'retrieved_event_records': [],
                            'semantic_retrieval_status': 'weaviate_resolved_history_retrieved'}
        self.assertEqual(json.loads(messages[1]['content']), expected_context)
        self.assertEqual(messages[2]['content'], 'original invalid response')
        self.assertTrue(repair)
        self.assertLessEqual(budget, 1000)
        self.assertEqual(json.loads(out.getvalue())['raw_response'], 'original model output')

    def test_http_responses_are_bounded_and_errors_rejected(self):
        for body in [b'x'*65537, b'{"error":"busy"}', b'[]', b'not json']:
            response = MagicMock()
            response.__enter__.return_value.read.return_value = body
            opener = MagicMock()
            opener.open.return_value = response
            with patch.object(r.urllib.request, 'build_opener', return_value=opener), self.assertRaises(ValueError):
                r.request('/health')
        with self.assertRaisesRegex(ValueError, 'redirect'):
            r.NoRedirect().redirect_request(None, None, None, None, None, 'https://other')


if __name__ == '__main__':
    unittest.main()
