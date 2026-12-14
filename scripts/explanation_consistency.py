"""Limited numerical prose audit. Never certifies prose or changes decisions."""
import argparse
from decimal import Decimal, InvalidOperation
import json
from pathlib import Path
import re

VERSION = "numeric-prose-review/v1"
NUMBER = r"(?<![\w.,+-])[+-]?\d+(?:\.\d+)?(?!\w|[.,]\d|\s*[%/])"
# Deliberately narrow: no negation, pronoun resolution, safety judgement or
# general language inference. Unsupported language remains unreviewed.
RELATION = re.compile(
    rf"(?P<left>{NUMBER})\s*(?:ppm\s*)?"
    r"(?:(?:is|falls|lies)\s+)?"
    r"(?P<relation>less than or equal to|greater than or equal to|equal to|"
    r"less than|greater than|below|above|at least|at most)\s+"
    r"(?:the\s+)?(?:threshold\s+(?:of\s+)?)?"
    rf"(?P<right>{NUMBER})(?:\s*ppm)?", re.I)
FUSED = re.compile(r"(?:fused(?:\s+ppm)?\s+(?:value|concentration)|weighted\s+concentration)"
                   rf"\s*(?:of|is|:|=)\s*(?P<value>{NUMBER})", re.I)
DISPERSION = re.compile(rf"\bdispersion(?:_ppm)?\s*(?:of|is|:|=)\s*(?P<value>{NUMBER})", re.I)
THRESHOLD = re.compile(rf"\bthreshold(?:_ppm)?\s*(?:of|is|:|=)\s*(?P<value>{NUMBER})", re.I)

FIELD = r"(?:(?:fusion\.)?fused_ppm|fused concentration|fused ppm value|weighted concentration|dispersion_ppm|dispersion|threshold_ppm|threshold)"
OPERATORS = r"less than or equal to|greater than or equal to|equal to|less than|greater than|below|above|exceeds|at least|at most"
FIELD_COMPARISON = re.compile(
    rf"(?P<left_field>{FIELD})(?:\s+value)?(?:\s*\(\s*{NUMBER}\s*\)|\s+(?:of|is)\s+{NUMBER}\s*(?:ppm)?)?"
    rf"\s+(?:is\s+)?(?P<relation>{OPERATORS})\s+(?P<half>half(?:\s+of)?\s+)?(?:the\s+)?(?P<right_field>{FIELD})", re.I)
NUMBER_FIELD_COMPARISON = re.compile(
    rf"(?P<left_number>{NUMBER})\s*(?:ppm)?(?:,\s*which)?\s+(?:is\s+)?"
    rf"(?P<relation>{OPERATORS})\s+(?P<half>half(?:\s+of)?\s+)?(?:the\s+)?(?P<right_field>{FIELD})", re.I)

def field_name(text):
    text = text.lower()
    if 'dispersion' in text:
        return 'dispersion_ppm'
    if 'threshold' in text:
        return 'threshold_ppm'
    return 'fused_ppm'

def unsupported_prefix(text, start):
    return re.search(r'\b(not|never|if|unless|suppose|hypothetically|previous|prior|earlier|historical)\b[^.;!?]*$',
                     text[:start], re.I) is not None

def comparison(left, relation, right):
    return {
        'below': left < right, 'less than': left < right,
        'above': left > right, 'greater than': left > right, 'exceeds': left > right,
        'equal to': left == right, 'at least': left >= right,
        'greater than or equal to': left >= right,
        'at most': left <= right, 'less than or equal to': left <= right,
    }[relation.lower()]

def number(value):
    if isinstance(value, bool):
        raise ValueError("Boolean is not a numerical reference")
    try:
        result = Decimal(str(value))
    except InvalidOperation as error:
        raise ValueError("Invalid numerical reference") from error
    if not result.is_finite():
        raise ValueError("Non-finite numerical reference")
    return result

def references(context):
    fusion = context['fusion']
    return {key: number(value) for key, value in {
        'fused_ppm': fusion['fused_ppm'],
        'dispersion_ppm': fusion['dispersion_ppm'],
        'threshold_ppm': context['threshold_ppm'],
    }.items()}

def prompt_reference(context):
    ref = references(context)
    fused, threshold = ref['fused_ppm'], ref['threshold_ppm']
    relation = 'below' if fused < threshold else 'above' if fused > threshold else 'equal to'
    return (
        ' Arithmetic reference derived from the supplied engine values: '
        f"fused_ppm={fused}; threshold_ppm={threshold}; fused_ppm is {relation} threshold_ppm; "
        f"dispersion_ppm={ref['dispersion_ppm']}. "
        'Use these values and the correct comparison in your explanation. Do not substitute '
        'a previous event\'s numbers. Explain relevant dispersion and temporal evidence too. '
        'This arithmetic reference does not choose your recommendation or the crew result.'
    )

def audit(raw_response, context):
    report = {'version': VERSION, 'status': 'not_reviewable', 'issues': [], 'checked_claims': [],
              'coverage': 'Explicit literal numeric comparisons and labeled fused/dispersion/threshold values only; '
                          'Includes explicit current-field comparisons and half-of references. Other prose, negation, units, temporal interpretation and policy meaning are not certified.',
              'prose_verified': False, 'affects_authorization': False,
              'reference_assurance': 'Supplied engine context; this audit does not authenticate or recompute fusion.'}
    try:
        ref = references(context)
        payload = json.loads(raw_response)
        text = payload['reasoning']
        if not isinstance(text, str):
            raise ValueError('Reasoning is not a string')
    except (KeyError, TypeError, ValueError) as error:
        report['error'] = str(error)
        return report
    report['references'] = {k: str(v) for k, v in ref.items()}
    for field, pattern in [('fused_ppm', FUSED), ('dispersion_ppm', DISPERSION), ('threshold_ppm', THRESHOLD)]:
        for match in pattern.finditer(text):
            if unsupported_prefix(text, match.start()):
                continue
            quoted = number(match['value'])
            claim = {'kind': 'quoted_value', 'field': field, 'text': match[0],
                     'span': list(match.span()), 'expected': str(ref[field]), 'consistent': quoted == ref[field]}
            report['checked_claims'].append(claim)
            if not claim['consistent']:
                report['issues'].append({**claim, 'code': 'quoted_value_mismatch'})
    for match in RELATION.finditer(text):
        # Reject contexts our small matcher cannot interpret safely. The scanner
        # must not turn negated or hypothetical claims into confident judgements.
        if unsupported_prefix(text, match.start()):
            continue
        left, right = number(match['left']), number(match['right'])
        relation = match['relation'].lower()
        consistent = comparison(left, relation, right)
        claim = {'kind': 'literal_comparison', 'text': match[0], 'span': list(match.span()),
                 'consistent': consistent}
        report['checked_claims'].append(claim)
        if not consistent:
            report['issues'].append({**claim, 'code': 'false_literal_comparison'})
    for pattern in [FIELD_COMPARISON, NUMBER_FIELD_COMPARISON]:
        for match in pattern.finditer(text):
            if unsupported_prefix(text, match.start()):
                continue
            left = (ref[field_name(match['left_field'])] if 'left_field' in match.groupdict()
                    else number(match['left_number']))
            right = ref[field_name(match['right_field'])]
            if match['half']:
                right /= 2
            claim = {'kind': 'reference_comparison', 'text': match[0], 'span': list(match.span()),
                     'left_reference': str(left), 'right_reference': str(right),
                     'consistent': comparison(left, match['relation'], right)}
            report['checked_claims'].append(claim)
            if not claim['consistent']:
                report['issues'].append({**claim, 'code': 'false_reference_comparison'})
    report['status'] = ('contradiction_detected' if report['issues'] else
                        'no_detected_contradiction' if report['checked_claims'] else 'no_supported_claims')
    return report

def review_run(run):
    results = []
    for row in json.loads((run / 'agent-run.json').read_text()):
        for index, attempt in enumerate((row.get('stage') or {}).get('attempts', [])):
            response = attempt.get('response')
            if not response:
                continue
            messages = response.get('metadata', {}).get('request', {}).get('messages', [])
            context = {}
            for message in messages:
                if message.get('role') != 'user':
                    continue
                try:
                    candidate = json.loads(message['content'])
                except (KeyError, TypeError, ValueError):
                    continue
                if isinstance(candidate, dict) and 'fusion' in candidate:
                    context = candidate
                    break
            results.append({'case': row['event']['event_id'], 'attempt': index,
                            'review': audit(response['raw_response'], context)})
    return {'version': VERSION, 'run': str(run), 'responses_reviewed': len(results),
            'responses_with_detected_contradictions': sum(r['review']['status'] == 'contradiction_detected' for r in results),
            'prose_verified': False, 'results': results}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    report = review_run(args.run)
    with args.output.open('x') as output:
        output.write(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: v for k, v in report.items() if k != 'results'}, indent=2))
    # Exit is a review signal, not a changed ADAM authorization outcome.
    return 1 if report['responses_with_detected_contradictions'] else 0

if __name__ == '__main__':
    raise SystemExit(main())
