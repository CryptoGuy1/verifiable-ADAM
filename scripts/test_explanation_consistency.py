import copy
import io
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import MagicMock, patch
import explanation_consistency as review
import adam_reasoner
import llama_runtime

def context(fused=890, threshold=800, dispersion=160):
    return {'fusion': {'fused_ppm': fused, 'dispersion_ppm': dispersion}, 'threshold_ppm': threshold,
            'primary': {'data_kind': 'synthetic'}, 'temporal': {'baseline': 400},
            'prior_resolved_events': [{'unchanged': 'CO₂ evidence with spaces'}]}

def raw(text, classification='NORMAL'):
    return json.dumps({'classification': classification, 'confidence': 0.6, 'severity': 'LOW',
        'reasoning': text, 'recommended_action': 'RequestHumanReview',
        'contributing_factors': ['fusion'], 'requires_human_review': True})

class NumericalReviewTests(unittest.TestCase):
    def test_below_equal_above_independently_expected(self):
        for value, relation in [(799, 'below'), (800, 'equal to'), (801, 'above'),
                                (400, 'below'), (1200, 'above'), (0, 'below')]:
            with self.subTest(value=value):
                text = f'The fused concentration is {value} ppm. {value} ppm is {relation} the threshold of 800 ppm.'
                report = review.audit(raw(text), context(value))
                self.assertEqual(report['status'], 'no_detected_contradiction')
                self.assertFalse(report['prose_verified'])
                self.assertIn(f'is {relation} threshold_ppm', review.prompt_reference(context(value)))

    def test_false_comparisons_and_exact_equality(self):
        for text in ['890.0 is below the threshold of 800 ppm', '800 is below 800',
                     '800 is above 800.', '799 is greater than 800', '801 is at most 800']:
            with self.subTest(text=text):
                self.assertIn('false_literal_comparison', [i['code'] for i in review.audit(raw(text),context())['issues']])

    def test_decimal_comparisons_and_other_threshold(self):
        for text in ['799.999 is below 800', '800.001 is above 800',
                     '1000 is at least 1000', '1000 is less than or equal to 1000']:
            self.assertEqual(review.audit(raw(text), context())['status'], 'no_detected_contradiction')
        self.assertIn('is equal to threshold_ppm', review.prompt_reference(context(1000,1000)))

    def test_misquoted_numbers_and_numeric_equivalence(self):
        wrong=review.audit(raw('The fused ppm value of 890.0 is above 800. The dispersion of 16 ppm.'),context())
        self.assertEqual([(i.get('field'), i['code']) for i in wrong['issues']], [('dispersion_ppm','quoted_value_mismatch')])
        self.assertEqual(review.audit(raw('The dispersion is 160.00 ppm.'),context())['status'],'no_detected_contradiction')
        self.assertEqual(review.audit(raw('The weighted concentration of 820 ppm.'),context())['issues'][0]['field'],'fused_ppm')

    def test_does_not_force_recommendation_to_match_fusion(self):
        report=review.audit(raw('890 is above 800.', classification='NORMAL'),context())
        self.assertEqual(report['status'],'no_detected_contradiction')
        self.assertFalse(report['affects_authorization'])

    def test_missing_malformed_and_unsupported_are_not_success_certificates(self):
        for response, ctx in [('bad', context()), ('[]',context()), ('{}',context()),
                              (raw('ok'),{}), (raw('ok'),context(float('nan')))]:
            self.assertEqual(review.audit(response,ctx)['status'],'not_reviewable')
        for text in ['The concentration is safe.', 'It is not below the threshold.',
                     'If 890 is below 800, do something.', 'It is not true that 890 is below 800.']:
            self.assertEqual(review.audit(raw(text),context())['status'],'no_supported_claims')

    def test_explicit_field_comparisons_and_half_references(self):
        for text, ctx in [
            ('The dispersion_ppm (20.0) exceeds half of the fused concentration.', context(1010,1000,20)),
            ('800 ppm, which exceeds the threshold.', context(800,800,20)),
            ('The fused_ppm value is below the threshold_ppm.', context()),
        ]:
            with self.subTest(text=text):
                self.assertIn('false_reference_comparison', [i['code'] for i in review.audit(raw(text),ctx)['issues']])
        for text in ['The fused_ppm value is above the threshold_ppm.',
                     'The dispersion_ppm is below half of the fused concentration.']:
            self.assertEqual(review.audit(raw(text),context())['status'],'no_detected_contradiction')

    def test_historical_and_hypothetical_quotes_are_not_current_value_claims(self):
        for text in ['The previous dispersion is 16 ppm.', 'If the dispersion is 16 ppm, review it.']:
            self.assertEqual(review.audit(raw(text),context())['status'],'no_supported_claims')

    def test_installer_refuses_unknown_edits_and_preserves_original(self):
        import install_explanation_review as installer
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp); source=root/'bundle';source.mkdir()
            target=root/'repo';(target/'scripts').mkdir(parents=True)
            for name in ['adam_reasoner.py','explanation_consistency.py','llama_runtime.py','adam_reasoner_llama.py']:
                (source/name).write_text('new '+name)
                if name!='explanation_consistency.py':
                    (target/'scripts'/name).write_text('new '+name)
            adapter=target/'scripts/adam_reasoner.py'
            adapter.write_text('unknown operator changes')
            with self.assertRaisesRegex(ValueError,'Unknown installed adapter'):
                installer.install(source,target,root/'refused')
            self.assertFalse((root/'refused').exists())
            self.assertEqual(adapter.read_text(),'unknown operator changes')
            adapter.write_text('known baseline')
            with patch.object(installer,'BASE_ADAPTER',installer.digest(adapter)):
                installer.install(source,target,root/'setup')
            self.assertEqual((root/'setup/adam_reasoner-before.py').read_text(),'known baseline')
            self.assertEqual(adapter.read_bytes(),(source/'adam_reasoner.py').read_bytes())
            with self.assertRaises(FileExistsError):
                installer.install(source,target,root/'setup')

    def test_comma_terminated_number_is_a_complete_claim(self):
        report=review.audit(raw('The anomaly has a fused ppm value of 640000000, which is within the threshold of 800 ppm.'),context(640,800,120))
        self.assertEqual(report['status'],'contradiction_detected')
        self.assertIn('fused_ppm',[i.get('field') for i in report['issues']])
        self.assertEqual(review.audit(raw('890 is below 800, so review it.'),context())['status'],'contradiction_detected')

    def test_grouped_numbers_are_not_matched_as_partial_literals(self):
        for text in ['The fused concentration is 1,000 ppm.', '1,000 is below 800.', '890 is below 1,000 ppm.']:
            self.assertEqual(review.audit(raw(text),context())['status'],'no_supported_claims')

    def test_no_mutation_and_report_can_be_reproduced(self):
        ctx=context();before=copy.deepcopy(ctx);response=raw('890 is below 800')
        report=review.audit(response,ctx)
        self.assertEqual(ctx,before)
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)
            (p/'agent-run.json').write_text(json.dumps([{'event':{'event_id':'fresh'},'stage':{'attempts':[
                {'response':{'raw_response':response,'metadata':{'request':{'messages':[
                    {'role':'user','content':json.dumps(ctx)}]}}}}]}}]))
            result=review.review_run(p)
            self.assertEqual(result['results'][0]['review'],report)
            self.assertEqual(result['responses_with_detected_contradictions'],1)

    def test_opt_in_adapter_retains_fields_context_reply_and_budget(self):
        ctx=context();response=raw('890 is below 800')
        for enabled in [False,True]:
            stdin=MagicMock();stdin.buffer=io.BytesIO(json.dumps({'context':ctx,'remaining_ms':1000}).encode())
            with patch.dict(os.environ,{'VERI_ADAM_EXPLANATION_REVIEW':'1' if enabled else '0'}), \
                 patch.object(sys,'argv',['adapter','qwen3:0.6b']),patch.object(sys,'stdin',stdin), \
                 patch.object(sys,'stdout',io.StringIO()) as out, \
                 patch.object(llama_runtime,'infer',return_value={'raw_response':response,'metadata':{}}) as infer:
                adam_reasoner.main(runtime='llama')
            args=infer.call_args.args
            self.assertEqual(json.loads(args[2][1]['content']),ctx)
            self.assertEqual(len(args[1]['required']),7)
            self.assertLessEqual(args[3],1000)
            self.assertEqual(json.loads(out.getvalue())['raw_response'],response)
            metadata=json.loads(out.getvalue())['metadata']
            self.assertEqual('explanation_review' in metadata,enabled)
            if enabled:
                self.assertEqual(metadata['explanation_review']['status'],'contradiction_detected')
                self.assertIn('fused_ppm is above threshold_ppm',args[2][0]['content'])

if __name__=='__main__':
    unittest.main()
