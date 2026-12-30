#!/usr/bin/env python3
"""A client that knows the program only from its own help, and 20 tasks for it (plan §29.9, GATE-ROBOT-01).

    python3 -I docs_client.py FCONC [--hide WORD]... [--only TASK]...

It reads `fconc robot-docs` and `fconc capabilities` and nothing else of the project; the example files come from
`robot-docs file`. A word that it sends must stand in the task's question, in the help that it has read or in an earlier
answer, and a field that it reads must be named in that command's help. If not, the task ends as `untold`: then the help
does not suffice. Numbers are its own business. Each result is held against a value from somewhere else: a formula
worked out here, a public fact, or another command.

One line of JSON for each task, then one with the counts; exit 0 if all are done, else 3. `--hide WORD` takes a word out
of all help that it reads, to show that it notices.
"""
import argparse
from datetime import datetime, timezone
from fractions import Fraction
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

NUMBER = re.compile(r'-?\d+(\.\d+)?')
TASKS = []


class Untold(Exception):
    """The help does not say what the next step needs."""


def names(text, word):
    """Whether a text has the word as a whole: `--tests` is not in `--tests-per-day`."""
    return re.search(rf'(?<![\w-]){re.escape(word)}(?![\w-])', text) is not None


def strings(value, above=''):
    """Every text of an answer, each with the name of its field before it."""
    if isinstance(value, dict):
        for key, one in value.items():
            yield from strings(one, key)
    elif isinstance(value, list):
        for one in value:
            yield from strings(one, above)
    else:
        yield f'{above}: {value}'


class Answer:
    """What a command said. Only fields that its help names can be read."""

    def __init__(self, client, page, whole, code):
        self.client, self.page, self.whole, self.exit = client, page, whole, code

    def get(self, *path):
        value = self.whole['data']
        for key in path:
            if isinstance(key, str):
                self.page.need(key)
                if key not in value:
                    raise Untold(f'the help names the field {key}, and the answer does not have it: {str(value)[:200]}')
            value = value[key]
        return value

    def refused(self):
        """The refusal of a rule that stopped the command."""
        assert self.whole['status'] == 'refused', self.whole['data']
        return self.whole['refusal']

    def explained(self):
        """What the first of the next steps says about the refusal."""
        first = self.whole['next_actions'][0]
        told = self.client.say([*first['verb'].split(), *first['argv']])
        assert told.exit == 0 and told.whole['data']['code'] == self.refused()['code'], told.whole
        return told.whole['data']


class Page:
    """The help of one command."""

    def __init__(self, client, command):
        self.client, self.command = client, command
        self.data = client.help(*command.split())
        self.texts = list(strings(self.data))

    def need(self, word):
        if not any(names(text, word) for text in self.texts):
            raise Untold(f'the help of {self.command} does not name {word}')
        return word

    def says(self, word, *about):
        """The word, if one text of the help names it together with all of these."""
        if not any(names(text, word) and all(one.lower() in text.lower() for one in about) for text in self.texts):
            raise Untold(f'no text in the help of {self.command} has {word} with {", ".join(about)}')
        return word

    def example(self, part=''):
        """An example's input file, as the program prints it."""
        for file in self.data['example_files']:
            if part in file['path']:
                return json.loads(self.client.help('file', file['path'])['text'])
        raise Untold(f'{self.command} has no example file with {part!r}')

    def put(self, file, *path, value):
        """Changes a field of an input file that the help names."""
        *before, last = path
        for key in before:
            file = file[self.need(key) if isinstance(key, str) else key]
        self.client.may_say(value)
        file[self.need(last)] = value

    def run(self, *words):
        for word in words:
            if word.startswith('--'):
                self.need(word)
            else:
                self.client.may_say(word)
        return self.client.say([*self.command.split(), *words], self)

    def session(self, line, answer):
        """Sends a first line, then for each reply the line that `answer` gives for it, until that is None."""
        self.client.calls += 1
        with subprocess.Popen([*self.client.fconc, *self.command.split()], stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, text=True, encoding='utf-8') as program:
            reply = None
            while line is not None:
                program.stdin.write(json.dumps(line) + '\n')
                program.stdin.flush()
                reply = json.loads(program.stdout.readline())
                line = answer(reply)
            program.stdin.close()
            return reply, json.loads(program.stdout.read())


class Client:
    """The program as somebody sees it who has its help and nothing else."""

    def __init__(self, fconc, folder, question, hidden):
        self.fconc, self.folder, self.hidden = fconc, Path(folder), hidden
        self.known, self.calls = [question], 0

    def say(self, words, page=None):
        self.calls += 1
        out = subprocess.run([*self.fconc, *words], capture_output=True, text=True, encoding='utf-8')
        text = out.stdout
        for word in self.hidden if words[0] in ('robot-docs', 'capabilities') else ():
            text = re.sub(rf'(?<![\w-]){re.escape(word)}(?![\w-])', '…', text)
        answer = Answer(self, page, json.loads(text), out.returncode)
        self.known += strings(answer.whole)
        return answer

    def help(self, *words):
        answer = self.say(['robot-docs', *words])
        if answer.exit:
            raise Untold(f'robot-docs {" ".join(words)}: {answer.whole["data"]}')
        return answer.whole['data']

    def find(self, *words):
        """The one command whose line in the guide has all of these words."""
        rows = self.help('guide')['registry']['verbs']
        found = [row['name'] for row in rows if all(word.lower() in row['summary'].lower() for word in words)]
        if len(found) != 1:
            raise Untold(f'{len(found)} commands say {", ".join(words)}: {", ".join(found[:4])}')
        return Page(self, found[0])

    def may_say(self, word):
        """Numbers are free; every other word has to come from the question, the help or an earlier answer."""
        for part in re.split(r'[:;,]', word) if isinstance(word, str) else []:
            if part and not NUMBER.fullmatch(part) and not any(names(text, part) for text in self.known):
                raise Untold(f'neither the question nor the help says {part}')

    def save(self, name, value):
        path = self.folder / name
        path.write_text(value if isinstance(value, str) else json.dumps(value), encoding='utf-8')
        self.known.append(str(path))
        return str(path)


def task(kind, question):
    def add(do):
        TASKS.append((do.__name__, kind, question, do))
        return do
    return add


def exact(value):
    """An exact number of an answer: a decimal in quotes, or a fraction in two parts."""
    if isinstance(value, dict):
        return Fraction(int(value['numerator']), int(value['denominator']))
    return Fraction(value)


def same(found, right):
    assert found == right, f'found {found}, right is {right}'


def moment(*when):
    return int(datetime(*when, tzinfo=timezone.utc).timestamp()) * 1_000_000


# ---- the usual way ---------------------------------------------------------------------------------------------------

@task('usual', 'A clinker holds 65.5% CaO and 2.1% MgO, all of it from carbonates and fully calcined. By the rule of '
      'EPA, how many tonnes of CO2 did its minerals give off for each tonne of clinker?')
def clinker(client):
    page = client.find('CO2', 'raw minerals', 'tonne of clinker')
    none = page.says('0', 'if there is none')
    answer = page.run(
        '--route', page.says('h3', 'EPA'), '--cao-pct', '65.5', '--mgo-pct', '2.1',
        '--cao-residual-pct', none, '--cao-noncarbonate-pct', none,
        '--mgo-residual-pct', none, '--mgo-noncarbonate-pct', none)
    page.says('process_factor', 'tonnes of CO2 for one tonne of clinker')
    same(exact(answer.get('result', 'process_factor')),
         Fraction('0.655') * Fraction('0.785') + Fraction('0.021') * Fraction('1.092'))


@task('usual', 'A mix has 564 lb/yd3 of cement. How much is that in kg/m3?')
def cement_content(client):
    page = client.find('another unit', 'lb/yd3')
    answer = page.run('--value', '564', '--from', 'lb/yd3', '--to', 'kg/m3')
    page.says('numerator', 'exact value')
    same(exact(answer.get('result')), 564 * Fraction('0.45359237') / Fraction('0.764554857984'))


@task('usual', 'A mix is specified at 5500 psi. In the last 25 tests its strength had a standard deviation of 480 psi. '
      'Which average must it be designed for?')
def design_strength(client):
    page = client.find('average strength', 'must be designed for')
    page.says('--sd-psi', 'standard deviation')
    answer = page.run('--fc-psi', '5500', '--sd-psi', '480', '--tests', '25')
    page.says('required_strength', 'must be designed for')
    spread = Fraction('1.03') * 480
    same(exact(answer.get('required_strength')),
         max(5500 + Fraction('1.34') * spread, 5500 * Fraction('0.9') + Fraction('2.33') * spread))


@task('usual', 'A batch has 380 kg of cement, 150 kg of metered water and sand of 800 kg oven-dry weight, which holds '
      '5% water and absorbs 1.5%. No ice, admixture or wash water. What is its water-cement ratio?')
def water_cement(client):
    page = client.find('water-cement ratio', 'damp aggregate')
    page.says('--aggregates', 'oven-dry weight', 'absorption', 'fractions')
    none = page.says('0', 'does not have')
    answer = page.run(
        '--cementitious-kg', '380', '--metered-kg', '150', '--ice-kg', none, '--admixture-water-kg', none,
        '--wash-water-kg', none, '--wash-solids-kg', none, '--aggregates', '800:0.05:0.015', '--uptake',
        page.says('immediate', 'aggregate drier than its absorption'))
    page.says('dosage_w_cm', 'ratio of water')
    same(exact(answer.get('dosage_w_cm')), (150 + 800 * Fraction('0.035')) / 380)


@task('usual', 'A truck in Chicago was loaded on 4 July 2026 at 07:30 by the clock on the wall. When was that in UTC?')
def clock(client):
    page = client.find('local clock time into UTC')
    file = page.example('chicago')
    page.put(file, 'mode', value=page.says('civil_to_utc', 'from local time to UTC'))
    for key, value in (('month', '7'), ('day', '4'), ('hour', '7'), ('minute', '30')):
        page.put(file, 'local', key, value=value)
    answer = page.run('--input', client.save('clock.json', file))
    page.says('utc_us', 'microseconds since 1970')
    # Chicago is five hours behind UTC in July.
    same(int(answer.get('utc_us')), moment(2026, 7, 4, 12, 30))


@task('usual', 'A cement mill fills a silo. If every one of the coming hours cost 50 dollars per MWh, in which hours '
      'should it run, and what would its energy cost?')
def mill(client):
    page = client.find('coming hours', 'mill', 'silo')
    file = page.example()
    page.says('price_usd_per_mwh', 'one more MWh costs')
    for number in range(len(file['hours'])):
        page.put(file, 'hours', number, 'price_usd_per_mwh', value='50')
    answer = page.run('--input', client.save('mill.json', file))
    page.says('run', 'the mill', 'true')
    hours = sum(row['run'] for row in answer.get('hours'))
    assert 0 < hours < len(file['hours']), hours
    page.says('energy_usd', 'plan')
    same(exact(answer.get('plan', 'energy_usd')), Fraction(hours * int(file['mill']['power_kw']) * 50, 1000))


@task('usual', 'There is a cement plant in Mason City, Iowa (IA). Does the limit on silica dust in the rule of 2024 '
      'for mines bind it on 2026-12-25, by what is known on that day, or does an older limit?')
def silica(client):
    plants = client.find('US cement plants', 'archived MSHA')
    number, name = plants.says('msha_id', 'short row'), plants.says('name', 'short row')
    [site] = [row[number] for row in plants.run('--state', 'IA').get('plants') if 'mason city' in row[name].lower()]
    page = client.find('federal rules', 'cement plant', 'ready-mixed')
    page.says('--record', 'known on that day')
    answer = page.run('--site', site, '--valid', '2026-12-25', '--record', '2026-12-25')
    page.says('binds', 'Yes, No or Indeterminate')
    page.says('stayed_from', 'first day of a stay')
    rules = [row for row in answer.get('rules') if 'silica' in json.dumps(row).lower()]
    # A court stayed the rule of 2024 in April 2025, and MSHA's older limits hold on.
    stayed = [row for row in rules if row['stayed_from']]
    assert stayed and all(row['binds'] == 'No' and row['stayed_from'][:4] == '2025' for row in stayed), rules
    assert any(row['binds'] == 'Yes' for row in rules if not row['stayed_from']), rules


@task('usual', 'Which built-in dispatcher earns the most on the simulated ready-mix day with the seed 10007?')
def dispatchers(client):
    page = client.find('one simulated ready-mix day', 'built-in dispatcher')
    page.says('total', 'whole cents', 'sum of the other lines')
    earned = {}
    for kind in ('nearest', 'rolling', 'punctual'):
        page.says(kind, '--dispatcher')
        earned[kind] = int(page.run('--seed', '10007', '--dispatcher', kind).get('money', 'total'))
    assert len(set(earned.values())) == 3, earned
    # The command that compares two of them plays the same day by itself.
    pairs = client.find('two built-in dispatchers', 'paired difference')
    pairs.says('each_day', '[seed, first, second]', 'whole cents')
    for first, second in (('nearest', 'rolling'), ('rolling', 'punctual')):
        both = pairs.run('--days', '2', '--from', '10007', '--first', first, '--second', second)
        [day] = [row for row in both.get('each_day') if row[0] == '10007']
        same([int(cents) for cents in day[1:]], [earned[first], earned[second]])


@task('usual', 'Work out the design strength for 4000 psi with a standard deviation of 600 psi in 30 tests, keep a '
      'record of it, and show later that the same answer comes again.')
def record(client):
    work = client.find('average strength', 'must be designed for')
    words = ['--fc-psi', '4000', '--sd-psi', '600', '--tests', '30']
    same(exact(work.run(*words).get('required_strength')), 4000 + Fraction('2.33') * 600 - 500)
    page = client.find('print a certificate')
    page.says('how_to_keep_a_record', 'Save two files')
    kept = page.run(*work.command.split(), *words).whole
    again = client.find('certificate', 'run', 'same bytes')
    answer = again.run('--certificate', client.save('certificate.json', kept))
    again.says('same_answer', 'byte for byte')
    assert answer.exit == 0 and answer.get('same_answer') is True, answer.whole['data']
    # With one number of the record changed it must not pass.
    again.says('222', 'any change is refused')
    changed = client.save('changed.json', json.dumps(kept).replace('"600"', '"500"'))
    same(again.run('--certificate', changed).refused()['code'], 'FCONC-REF-222')


@task('usual', "May a business work with the numbers of USGS's monthly cement report?")
def rights(client):
    page = client.find('terms allow one use')
    source = page.says('USGS-14', "USGS's monthly cement report")
    answer = page.run('--source', source, '--op', page.says('CommercialAnalysis', 'work with it for a business'))
    # What a federal agency writes is in the public domain (17 USC 105).
    assert answer.get('allowed') is True and answer.get('quotes'), answer.whole['data']


@task('usual', 'Dispatch the simulated day with the seed 10007 yourself, and earn money with it.')
def dispatching(client):
    page = client.find('any program dispatch simulated days')
    page.says('reset', 'starts a day')
    page.says('step', 'an empty list waits')
    page.says('load', 'truck', 'order')
    page.says('seen', 'half cubic yards', 'metres')
    for field in ('now', 'plants', 'trucks', 'phase', 'plant', 'orders', 'order', 'start', 'wanted', 'sent', 'poured',
                  'road_m'):
        page.says(field, 'VIEW has')
    page.says('idle', 'only such a truck can be sent')

    def decide(reply):
        if 'done' in reply:
            return None
        assert 'seen' in reply, reply
        seen, actions, idle = reply['seen'], [], {}
        for number, truck in enumerate(seen['trucks']):
            if truck['phase'] == 'idle':
                idle.setdefault(int(truck['plant']), []).append(number)
        for order in seen['orders']:
            roads = [int(metres) for metres in order['road_m']]
            near = min(range(len(roads)), key=roads.__getitem__)
            # Twenty minutes at the plant, the road at 10 metres a second, and one truck's concrete ahead of the crew.
            early = int(seen['now']) < int(order['start']) - 1200 - roads[near] // 10
            ahead = int(order['sent']) - int(order['poured'])
            if int(order['wanted']) > 0 and not early and ahead <= 17 and idle.get(near):
                actions.append({'load': {'truck': str(idle[near].pop(0)), 'order': order['order']}})
        return {'step': actions}

    reply, envelope = page.session({'reset': '10007'}, decide)
    page.says('done', 'its money', 'ceiling')
    day = reply['done']
    total, luck, ceiling = int(day['money']['total']), int(day['bad_luck']), int(day['ceiling'])
    page.says('ceiling', 'total plus bad_luck is at most')
    # The most that anybody can earn on this day is the same, whoever dispatches it.
    played = client.find('one simulated ready-mix day', 'built-in dispatcher')
    same(ceiling, int(played.run('--seed', '10007', '--dispatcher', 'nearest').get('ceiling')))
    assert total > 0 and total + luck <= ceiling and envelope['exit'] == 0, day


# ---- a refusal, and what to do next ----------------------------------------------------------------------------------

@task('refusal', 'Which federal rules is a ready-mixed concrete plant under on 2026-12-25?')
def both_days(client):
    page = client.find('federal rules', 'cement plant', 'ready-mixed')
    words = ['--site', page.says('ready-mix', 'every plant that mixes concrete'), '--valid', '2026-12-25']
    hint = page.run(*words).explained()['fix_hint']
    [missing] = [option for option in re.findall(r'--[a-z]+', hint) if option not in words]
    answer = page.run(*words, missing, '2026-12-25')
    # 29 CFR 1910.1053 and 1926.1153 bind whoever mixes concrete.
    assert any('silica' in json.dumps(row).lower() and row['binds'] == 'Yes' for row in answer.get('rules'))


@task('refusal', 'A clinker holds 65% CaO and 2% MgO, all from carbonates and calcined. How much CO2 is that for a '
      'tonne? Somebody told you that the command is called fconc kiln clinkers.')
def misspelled(client):
    failed = client.say(['kiln', 'clinkers', '--cao-pct', '65', '--mgo-pct', '2'])
    same((failed.exit, failed.whole['status']), (2, 'failed'))
    first = failed.whole['next_actions'][0]
    same(first['verb'], 'robot-docs')
    page = Page(client, ' '.join(first['argv']))
    none = page.says('0', 'if there is none')
    answer = page.run(
        '--route', page.says('carbonate-model', 'molar masses'), '--cao-pct', '65', '--mgo-pct', '2',
        '--cao-residual-pct', none, '--cao-noncarbonate-pct', none,
        '--mgo-residual-pct', none, '--mgo-noncarbonate-pct', none)
    page.says('gross_co2', 'their sum')
    # Molar masses in g/mol: CaO 56.077, MgO 40.304, CO2 44.009.
    right = 0.65 * 44.009 / 56.077 + 0.02 * 44.009 / 40.304
    assert abs(float(exact(answer.get('result', 'gross_co2'))) - right) < 2e-4, (answer.get('result'), right)


@task('refusal', 'Convert 100 short tons (st) to tonnes (t), in the Real world.')
def world(client):
    page = client.find('another unit', 'lb/yd3')
    words = ['--value', '100', '--from', 'st', '--to', 't']
    fix = page.run('--world', 'Real', *words).refused()['fix_cmd']
    verbs = client.say([*fix['verb'].split(), *fix['argv']]).whole['data']['verbs']
    [there] = next(row['worlds'] for row in verbs if row['name'] == page.command)
    same(exact(page.run('--world', there, *words).get('result')), Fraction('90.718474'))


@task('refusal', 'A file for a mill gives the price of its first hour as a bare number, 50. Make the program take it.')
def bare_number(client):
    page = client.find('coming hours', 'mill', 'silo')
    file = page.example()
    page.put(file, 'hours', 0, 'price_usd_per_mwh', value=50)
    refused = page.run('--input', client.save('mill.json', file))
    code, told = refused.refused()['code'], refused.explained()
    assert 'JSON number' in told['meaning'] and 'decimal string' in told['fix_hint'], told
    page.says(code.rsplit('-', 1)[1], 'without quotes')
    page.put(file, 'hours', 0, 'price_usd_per_mwh', value='50')
    answer = page.run('--input', client.save('mill.json', file))
    same((answer.exit, Fraction(answer.get('hours')[0]['price_usd_per_mwh'])), (0, 50))


@task('refusal', 'The purchaser allows 60 minutes until the concrete is discharged, by C94-21. It is 55 minutes since '
      'the first contact; the truck leaves in a minute and is empty 9 minutes later. How much sooner must it be sent?')
def too_late(client):
    page = client.find('discharged within', 'time and drum turns')
    minute = 60_000_000
    page.says('the_clock', 'One minute is 60000000')

    def checked(now):
        return page.run(
            '--stage', page.says('release', 'is not discharged yet'),
            '--source', page.says('purchaser', 'who set the limit'), '--edition', 'C94-21',
            '--valid-until-us', page.says('86400000000', '24 hours'), '--limit-min', '60',
            '--at-us', str(now * minute), '--latency-us', str(minute), '--to-discharge-us', str(9 * minute))

    late = checked(55)
    assert late.exit == 3 and 'sooner' in late.explained()['fix_hint'], late.whole['refusal']
    [over] = re.findall(r'([0-9.]+) more than', late.refused()['what'])
    same(Fraction(over), 5)
    page.says('remaining_us', 'Microseconds left')
    same(int(checked(55 - int(Fraction(over))).get('remaining_us')), 0)


@task('refusal', 'A mix is specified at 4000 psi, and its record has 22 tests with a standard deviation of 600 psi. '
      'Which average must it be designed for?')
def odd_count(client):
    page = client.find('average strength', 'must be designed for')
    hint = page.run('--fc-psi', '4000', '--sd-psi', '600', '--tests', '22').explained()['fix_hint']
    listed = re.search(r'next lower of ([0-9, and]+)', hint)
    assert listed, hint
    lower = max(count for count in map(int, re.findall(r'\d+', listed[1])) if count < 22)
    answer = page.run('--fc-psi', '4000', '--sd-psi', '600', '--tests', str(lower))
    spread = Fraction('1.08') * 600
    same(exact(answer.get('required_strength')),
         max(4000 + Fraction('1.34') * spread, 3500 + Fraction('2.33') * spread))


# ---- the version of an answer or a file ------------------------------------------------------------------------------

@task('version', 'Your reader knows answers of the contract version 1.1.0 and the form FMT-UNITS-CONVERT-OUT-1. '
      'Does it fit this program, and how many MJ are 10 kWh?')
def fits(client):
    whole = client.say(['capabilities']).whole
    same(whole['contract_version'], '1.1.0')
    [verb] = [row for row in whole['data']['verbs'] if row['output_schema'] == 'FMT-UNITS-CONVERT-OUT-1']
    page = Page(client, verb['name'])
    answer = page.run('--value', '10', '--from', 'kWh', '--to', 'MJ')
    same(sorted(answer.whole['data']), sorted(client.help('schema', verb['output_schema'])['fields']))
    checked = Page(client, 'envelope verify').run('--file', client.save('answer.json', answer.whole))
    same((checked.get('verified'), checked.get('contract_version')), (True, '1.1.0'))
    same(exact(answer.get('result')), 36)


@task('version', 'Somebody sends you an answer of fconc with the contract version 2.0.0. May you read it as one of '
      '1.1.0?')
def other_answer(client):
    whole = client.find('another unit', 'lb/yd3').run('--value', '1', '--from', 'st', '--to', 'lb').whole
    page = client.find('saved answer of fconc', 'right form')
    page.says('the_answer', 'exit 3 or 8', 'names the field')
    good = page.run('--file', client.save('answer.json', whole))
    same((good.exit, good.get('contract_version')), (0, '1.1.0'))
    other = page.run('--file', client.save('other.json', {**whole, 'contract_version': '2.0.0'}))
    error = other.whole['data']['error']
    assert other.exit in (3, 8) and 'contract_version' in error and '1.1.0' in error, other.whole['data']


@task('version', 'A file for the clock in Chicago says fconc.time.project.v2. Which version does this program take, '
      'and when is 15 January 2026, 12:00 in Chicago, in UTC?')
def other_file(client):
    page = client.find('local clock time into UTC')
    file = page.example('chicago')
    for key, value in (('month', '1'), ('day', '15'), ('hour', '12'), ('minute', '0')):
        page.put(file, 'local', key, value=value)
    page.put(file, 'schema', value='fconc.time.project.v2')
    failed = page.run('--input', client.save('clock.json', file))
    same(failed.exit, 2)
    [named] = re.findall(r'fconc\.time\.project\.v\d+', failed.whole['data']['error'])
    page.put(file, 'schema', value=page.says(named, 'schema'))
    # Six hours behind UTC in January.
    same(int(page.run('--input', client.save('clock.json', file)).get('utc_us')), moment(2026, 1, 15, 18, 0))


def main():
    asked = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    asked.add_argument('fconc', nargs='+')
    asked.add_argument('--hide', action='append', default=[])
    asked.add_argument('--only', action='append', default=[])
    args = asked.parse_args()
    ended = {'done': 0, 'untold': 0, 'wrong': 0}
    for name, kind, question, do in TASKS:
        if args.only and name not in args.only:
            continue
        with tempfile.TemporaryDirectory() as folder:
            client, how, why = Client(args.fconc, folder, question, args.hide), 'done', None
            try:
                do(client)
            except Untold as error:
                how, why = 'untold', str(error)
            except (AssertionError, KeyError, IndexError, ValueError, TypeError) as error:
                how, why = 'wrong', f'{type(error).__name__}: {error}'[:600]
        ended[how] += 1
        print(json.dumps({'task': name, 'kind': kind, 'ended': how, 'why': why, 'calls': client.calls}), flush=True)
    print(json.dumps({'tasks': sum(ended.values()), **ended}))
    return 0 if ended['done'] == sum(ended.values()) else 3


if __name__ == '__main__':
    sys.exit(main())
