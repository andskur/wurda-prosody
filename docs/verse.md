# Wurda Verse Metre Rules

This document states the metrical rules used by the `wurda-prosody` verse metre checker. Every rule is written in plain English from primary or open-access scholarly sources that were opened and checked directly during specification. Page numbers refer to printed page numbers of the cited work unless marked as PDF or section numbers.

No single numeric score is produced anywhere. Each metre receives one of four answers (`fits`, `close`, `does_not_fit`, or `cannot_tell`) together with line-by-line outcomes and plain-English reasons.

## Scope and Period Framing

Six verse forms are supported:

1. Germanic long line (`germanic_long_line`)
2. Fornyrðislag (`fornyrdislag`)
3. Málaháttr (`malahattr`)
4. Ljóðaháttr (`ljodahattr`)
5. Galdralag (`galdralag`)
6. Dróttkvætt (`drottkvaett`)

Texts in Proto-Germanic (`gem-pro`) may be checked against all six forms, but only `germanic_long_line` is reported as a form of that period. Any match with the five later Old Norse metres carries the label `modern_use` ("modern use of a later Norse metre"). When no specific metre is requested for a Proto-Germanic text, `germanic_long_line` appears first and the five later Norse metres follow as a separate group.

For early runic and Proto-Germanic texts, the `germanic_long_line` check covers alliteration only and always includes a note stating that rhythm was not judged and that alliteration alone does not prove verse, because short texts can alliterate by chance. This follows Marold (2011, p. 86), who rejects the Stentoften inscription (`DR 357`) as verse despite its alliteration because alliteration alone is not sufficient to prove metrical verse.

For Old English (`ang`), `germanic_long_line` is also the form of the period, and its rhythm is judged. The five Norse metres carry the label `modern_use` ("modern use of a Norse metre").

Input is normalised text (Latin orthography with standard vowel length and quality marks). Raw Younger Futhark is out of scope because it conflates voiced and unvoiced stops and merges vowels. A user's own text is always labelled `composition`, never `attested`.

## Alliteration (Staves)

Alliteration matches the onset sound of stressed syllables.

### Shared Germanic and Old Norse Rules

- A consonant alliterates only with the same consonant (Sievers 1893, §18.3, p. 37; Pettit 2023, p. 20 n. 26).
- Initial `h` clusters (`hl`, `hn`, `hr`, `hw`) alliterate with plain `h` and with each other; initial `kw`/`qu` alliterates with `k` (Sievers 1893, §18.3, p. 37).
- The clusters `sp`, `st`, and `sk` alliterate only with the exact same two-consonant cluster, never with plain `s` or with each other (Sievers 1893, §18.3, p. 37).
- Any stressed syllable beginning with a vowel (including diphthongs) alliterates with any other vowel-initial stressed syllable (Sievers 1893, §18.2, p. 36; Pettit 2023, p. 20 n. 26).

### Old Norse (`non`) Specific Alliteration

- In Old Norse, initial `j` (representing the non-syllabic glide in rising diphthongs such as `ja`, `jǫ`, `já`, `jó`, `jú`, developed from earlier falling diphthongs) alliterates with any vowel (Sievers 1893, §18.2 Anm., p. 36; Pettit 2023, p. 20 n. 26).
- Initial `hv` maps to `h`, `hl`/`hr`/`hn` map to `h`, and `kv` maps to `k` under the same onset rule as Proto-Germanic (Sievers 1893, §18.3, p. 37).

### Proto-Germanic (`gem-pro`) Specific Alliteration

- Existing `wurda-prosody` stave extraction applies unchanged for `gem-pro`: `hw`, `hl`, `hr`, `hn` carry stave `h`; `kw` carries stave `k`; `sp`, `st`, `sk` are self-alliterating; any vowel matches any vowel; and `j` is a consonant by default (matching `j` only) unless the explicit `--norse` option is set.

### Old English (`ang`) Specific Alliteration

The Old English rules come from Jakob Schipper, *A History of English Versification* (Oxford: Clarendon Press, 1910), which is in the public domain. The text was read in the Project Gutenberg edition (no. 43352). Page numbers are those of the printed table of contents, so they give the pages of a whole section.

- `c` alliterates with `c` and `g` with `g`, whether velar or palatal, also where `g` comes from Germanic *j* (*geong*, *gēar*). The dotted letters `ċ` and `ġ` are therefore read as `c` and `g` (§33, pp. 46-48).
- A consonant before a vowel alliterates with the same consonant before another consonant: *cyning* with *cræft*, *hūs* with *hlēapan* and *hnǣgan* (§33).
- `st`, `sc` and `sp` alliterate only with themselves (§33).
- All vowels alliterate with each other (§33).
- The prefixes `ā-`, `ge-`, `for-`, `geond-` and `oð-` never carry the stave. The prefixes `æt-`, `an-`, `bī-`, `be-`, `of-`, `ofer-`, `on-`, `tō-`, `under-`, `þurh-`, `wið-`, `wiðer-` and `ymb-` do not carry it in verbs, and normally do in nouns and adjectives (§18, pp. 24-28). Without a dictionary the verse checker skips only `ge-`, and only before letters that can begin a stem, so *geong* and *geard* stay whole. A caller with a dictionary passes the other prefixes in `VerseWord::unstressed_prefix`.
- Adverbs such as *onweg*, *ætsomne*, *beforan* and *þǣrinne* carry the stave on their second part. The rule file lists the words that Schipper names (§18).

## Sentence Stress and Unstressed Words

Word-class stress priority follows Sievers' account of Germanic sentence accent (*Satzbetonung*):

1. Nouns, adjectives, and main lexical stems normally carry primary stress (Sievers 1893, §22-24, pp. 42-44).
2. Finite verbs are subordinated to nouns in the same clause when placed together, though verbs can carry stress and alliteration in coordination or when no heavier word precedes them (Sievers 1893, §25, pp. 44-45). When a finite verb carries a stave in a Germanic long line (as in Tjurkö 1, `DR IK184`, *wurte runoz / an walhakurne*), the checker accepts it and records an informational note that a verb carries the stave.
3. Pronouns and pronominal adjectives tend to be unstressed (enclitic), but can receive rhetorical emphasis and carry a stave ahead of a noun when the line requires it (Sievers 1893, §27, pp. 45-46).
4. Prepositions, conjunctions, and particles are normally proclitic or enclitic and fall into unstressed dips, though they can occasionally take stress (Sievers 1893, §28, p. 46). Pronominal adverbs of place and time (such as *þar*, *hér*, *þá*, *nú*, *svá*) are likewise treated as unstressed enclitics (Sievers 1893, §26.3, p. 45).

For Old English, Schipper gives the same order (1910, §35, pp. 50-54): nouns, adjectives, infinitives and participles are strongest, finite verbs are weaker, and pronouns, pronominal adjectives (*monig*, *eall*, *fela*), adverbs of degree (*micle*, *swīðe*, *ful*), prepositions, conjunctions and particles are normally unstressed. He names the classes with examples. The word forms in `data/ang.toml` fill in those classes. The forms of "to be", "to have" and the helper verbs are listed as unstressed because he treats finite verbs as weaker than nouns, not because he lists them. When a finite verb comes first in the second half-line and the noun after it alliterates, as in *cwæð hē gūðcyning* (*Beowulf* 199), the checker takes the noun as the head stave and notes it as `verb_before_head_stave`. It needs the part of speech for this.

In the checker, stress is determined in this order:

1. An explicit stress mark supplied by the caller (`stressed` or `unstressed`).
2. A part-of-speech tag supplied by the caller or resolved from the lexicon (for `gem-pro`).
3. The language's cited list of normally unstressed words (pronouns, prepositions, conjunctions, particles, and finite auxiliaries; Sievers 1893, §§27-28, pp. 45-46). For Proto-Germanic and early runic (`gem-pro`), this list includes the archaic negation particles `ni` (Sievers 1893, §28, p. 46) and `nis` (Marold 2011, p. 92, Eggja C-1). Classical Old Norse (`non`) keeps `né` only and does not include `ni` or `nis`.
4. Otherwise, default the word to stressed and record an assumption (`assumed_stressed`).

If a line lacks enough staves among strongly stressed words, a pronoun, particle, preposition, conjunction, or auxiliary may be promoted to carry a stave (for example *sú* in *Atlamál* 1 or *hann* in *Háttatal* 1). Promotion is reported as an assumption, not as a miss (Sievers 1893, §§27-28, pp. 45-46). A pronoun or particle is never promoted to make up a half-line or full line of its own when the line has no naturally stressed word.

## Syllables, Weight, Resolution, and Merged Words

Syllable counting is based on the vowel and diphthong nuclei of each language's normalised spelling:

- **Old Norse (`non`) vowels:** short `a`, `e`, `i`, `o`, `u`, `y`, `ǫ`, `ø`; long `á`, `é`, `í`, `ó`, `ú`, `ý`, `æ`, `œ`, `ǿ`, `ǭ`. In modernised Icelandic spellings, `ö` is normalised to `ǫ` (keeping `ø` distinct where editions mark it). For Runic Norse normalised transcriptions (Nordström 2023, pp. 17-18; Brate 1911, pp. 233-236), macrons `ā`, `ē`, `ī`, `ō`, `ū`, `ǣ`, `ą̄` map to `á`, `é`, `í`, `ó`, `ú`, `æ`, `á`; nasal `ą` maps to `a`; `ʀ` maps to `r`; `ƀ` to `b`; `đ` to `d`; `æi` to `ei`; and `iau` to `jau`.
- **Old Norse (`non`) diphthongs:** `au`, `ei`, `ey`.
- **Proto-Germanic (`gem-pro`) vowels:** short `a`, `e`, `i`, `o`, `u`, `ą`, `į`, `ų`, `ǫ`; long `ā`, `ē`, `ī`, `ō`, `ū`, `ê`, `ô`, `ǭ`, `ą̄`, `į̄`, `ų̄`, `ǫ̂`.
- **Proto-Germanic (`gem-pro`) diphthongs:** `ai`, `au`, `eu`, `iu`.
- **Old English (`ang`) vowels:** short `a`, `æ`, `e`, `i`, `o`, `u`, `y`, `œ`; long `ā`, `ǣ`, `ē`, `ī`, `ō`, `ū`, `ȳ`, `œ̄`. The letters `ð` and `ƿ` are read as `þ` and `w`.
- **Old English (`ang`) diphthongs:** short `ea`, `eo`, `ie`, `io`, which count as a short vowel for weight; long `ēa`, `ēo`, `īe`, `īo`. Syllabic *l*, *m* and *n* (*tācn*, *bōsm*) are counted as no syllable of their own, although Schipper allows both counts after a long syllable (1910, §20, pp. 29-30).
- Non-syllabic glides (`j` before a vowel, `v`) do not create a separate syllable nucleus.

A stressed syllable is treated as **heavy** if it contains a long vowel or diphthong, or if its short vowel is followed by two or more consonants (or a geminate) within the word; otherwise it is **light** (short open syllable or short vowel followed by a single consonant before the next vowel).

### Resolution and Enclisis

- **Resolution:** Two adjacent syllables, the first short (light) and the second unstressed, may resolve to fill a single metrical position (Frog 2023, p. 20; Frog 2024, p. 10; Marold 2011, p. 74). In *dróttkvætt*, resolution is allowed in positions 1 through 4, never in the final strong position 5 (Frog 2023, p. 20).
- **Always report raw count:** Every line analysis reports both the raw syllable count and the count after resolution.
- **Merged words (enclisis):** Common Old Norse enclitic fusions such as *sá es/er* -> *sás*, *sú es/er* -> *sús*, *þat es/er* -> *þats*, *því at* -> *þvít*, *svá at* -> *svát*, and *þó at* -> *þótt* reduce two orthographic syllables to one metrical syllable (Finnur Jónsson 1892, p. 23; Sievers 1893, §60 Anm. 4, p. 94).

## Internal Rhyme (*Hending*) in Verse

Skaldic *hending* binds two stressed syllables inside the same line (Sievers 1893, §60.7, p. 93; Frog 2023, pp. 12, 21; O'Donoghue 2023):

- **Full rhyme (*aðalhending*):** Matching vowel nucleus and matching post-vocalic consonant sequence.
- **Half rhyme (*skothending*):** Differing vowel nuclei and matching non-empty post-vocalic consonant sequence.
- **Any syllable may rhyme:** Because second elements of compounds carry secondary stress (for example *jǫrmun-grundar* in the Karlevi stone), any stressed or compound-element syllable inside a word may participate in a rhyme pair (Frog 2023, p. 21; O'Donoghue 2023).
- **Partial coda matching (not whole consonant run):** Post-vocalic matching compares from the vowel through the shared consonants that close the syllable. Inflectional and derivational consonants (such as nominative `-r`, dental `-ð`, or `-t`) and post-consonantal glides (`j`, `v`) may be ignored (Sievers 1893, §60 Anm. 4, p. 94). For example, *folg-* rhymes with *fylg-(ð)* and *læt-(r)* rhymes with *heit-*.
- **Placement of the second rhyme:** In *dróttkvætt*, the second rhyme (*viðrhending*) falls on the second-to-last syllable (position 5) of the line (Finnur Jónsson 1892, p. 45; Frog 2023, pp. 20-21).
- **Vowel *a* and *ǫ* in full rhyme:** Sievers (1893, §60 Anm. 3, pp. 93-94) documents that among the older skalds, `a` rhymed with its *u*-umlaut `ǫ` (and `á` with `ǭ`, `e` with `ø`, `i` with `y`, `í` with `ý`) in *aðalhending*, for example *bǫnd* : *randa* and *glamma* : *skǫmmu*. By the 13th century these vowels had diverged enough to be treated separately. The checker accepts `a` : `ǫ` (and long `á` : `ǭ`) as full rhyme and always records an explicit assumption noting that the pair relies on early skaldic *u*-umlaut equivalence (Sievers 1893, pp. 93-94).
- **Missing rhyme in odd *dróttkvætt* lines:** Among the earliest skalds, omitting *skothending* in odd lines (*a*-lines) was commonplace, whereas even lines (*b*-lines) kept *aðalhending* regularly (Frog 2023, p. 23; Finnur Jónsson 1892, pp. 28, 45). A missing rhyme in an odd *dróttkvætt* line therefore yields `close`, not `does_not_fit`.

## The Six Metres

### 1. Germanic Long Line (`germanic_long_line`)

- **Period:** Proto-Germanic / early runic and inherited across Old Norse.
- **Structure:** Two half-lines (on-verse and off-verse) linked across a caesura (Marold 2011, pp. 74-75; Pettit 2023, p. 20 n. 26).
- **Staves:** The first stressed word of the second half-line carries the head stave (*höfuðstafr*). At least one stressed word (up to two) in the first half-line must alliterate with it (Sievers 1893, §18.1, p. 36; Marold 2011, p. 74; Pettit 2023, p. 20 n. 26). Unstressed syllables may precede the first stress.
- **Old English:** One stave must and two may stand in the first half-line, and the head stave falls on the first stressed syllable of the second (Schipper 1910, §34, pp. 48-50). A half-line has two stressed syllables and normally four members, and a member without stress may hold several syllables (§§21-23, pp. 30-35). The checker counts two to eight positions after resolution. The lengthened line with three stresses in each half-line (§§37-39, pp. 55-62) is not a form of its own here, and its longest half-lines are reported as too long. Late verse, such as Ælfric's, does not keep the older rules (§§33-34).
- **Early texts note:** For `gem-pro`, rhythm and syllable weight are not judged; the checker evaluates alliteration only and always reports `rhythm_not_judged`, adding that alliteration alone does not prove verse because short texts can alliterate by chance (Marold 2011, p. 86). When line breaks are chosen automatically, `germanic_long_line` never answers `fits`. If a bounded division alliterates, it answers `cannot_tell` with reason code `division_not_given` ("alliterates if divided like this; add line breaks to check it").

### 2. Fornyrðislag (`fornyrdislag`)

- **Period:** Old Norse (Eddic narrative metre).
- **Structure:** Normally four long lines (eight half-lines) per stanza (Pettit 2023, p. 3; Frog 2024, p. 10).
- **Positions and stresses:** Two stressed positions (occasionally up to three with secondary stress) and normally four metrical positions per half-line after resolution (Frog 2023, p. 10 n. 6; Frog 2024, p. 10). Minority three- and five-position half-lines also occur in *fornyrðislag* stanzas (Sievers 1893, §45.2-4, p. 68).
- **Alliteration:** Each long line obeys the long-line stave rule: head stave on the first stress of the off-verse, matching one or both stresses in the on-verse, and not normally on the fourth stress (Pettit 2023, p. 20 n. 26; Frog 2024, p. 10).
- **Stanza disambiguation:** Judged across the whole stanza alongside *málaháttr* (Sievers 1893, §52, pp. 78-79). *Fornyrðislag* requires that at least half of resolved half-lines have four or fewer positions. When a stanza is evenly balanced (half at four or fewer, half at five or more), both `fornyrdislag` and `malahattr` pass independently and carry an ambiguity note. Each verdict is computed from the metre's own rule alone, regardless of whether other metres are checked.

### 3. Málaháttr (`malahattr`)

- **Period:** Old Norse (Eddic speech metre).
- **Structure:** Normally four long lines (eight half-lines) per stanza, with each long line obeying the same stave rule as *fornyrðislag* (Sievers 1893, §49, p. 71; Pettit 2023, p. 3).
- **Positions and stresses:** Two stressed positions (up to four words with secondary stress) and normally five metrical positions per half-line after resolution, occasionally four (Sievers 1893, §49.1, §49.3, pp. 71-72) or six (Sievers 1893, §50.9, p. 78; §52a, p. 78). Lines longer than six resolved positions are rejected (Sievers 1893, §50.9, p. 78, describes seven-position lines as doubtful; see also Finnur Jónsson 1892, p. 42; Pettit 2023, p. 3; Frog 2023, p. 10 n. 6). Occasional four-position half-lines are attested in *Atlamál* (Sievers 1893, §49.3, p. 72).
- **Stanza disambiguation:** Because individual lines can overlap in length with *fornyrðislag* (Sievers 1893, §52, pp. 78-79), *málaháttr* requires that at least half of resolved half-lines have five or more positions. This verdict is independent of whether other metres are checked.

### 4. Ljóðaháttr (`ljodahattr`)

- **Period:** Old Norse (Eddic wisdom and dialogue metre).
- **Structure:** Two half-stanzas (six lines total), each consisting of a long line (two half-lines) followed by a full line (*Vollzeile*) (Pettit 2023, p. 3; Frog 2023, p. 19; Frog 2024, p. 10).
- **Alliteration:** Each long line obeys the long-line stave rule. Each full line alliterates within itself with two or three stressed syllables (sometimes up to four alliterating syllables) (Pettit 2023, p. 3; Sievers 1893, §57, pp. 82-83; Frog 2024, p. 10).
- **Full line cadence (Bugge's rule):** A full line avoids ending in a plain heavy trochee (`⏓ ×`). It normally ends catalectically in a heavy monosyllable or a resolved light disyllable (Finnur Jónsson 1892, p. 10, citing Bugge 1876; Sievers 1893, §195.1, pp. 232-233; Frog 2024, p. 10).

### 5. Galdralag (`galdralag`)

- **Period:** Old Norse (Eddic incantation metre).
- **Structure:** *Ljóðaháttr* extended with one or more additional full lines after a long line (typically seven or nine lines, with the extra full line often echoing the preceding one) (Pettit 2023, p. 3; Finnur Jónsson 1892, pp. 41-42; Frog 2023, p. 19 n. 25). At least one extra full line (three full lines total) is required; without it, the answer is `does_not_fit` with reason code `galdralag_extra_full_line_missing`.
- **Alliteration and cadence:** Same rules as *ljóðaháttr* on each long line and each full line, including Bugge's rule on full-line endings.

### 6. Dróttkvætt (`drottkvaett`)

- **Period:** Old Norse (skaldic court metre).
- **Structure:** Eight short lines per stanza (two four-line *helmingar*), paired into four couplets (Frog 2023, p. 20; O'Donoghue 2023).
- **Syllables and cadence:** Six metrical positions per line (after resolution in positions 1-4; no resolution in position 5), ending in a stressed syllable followed by an unstressed syllable (trochaic cadence) (Frog 2023, p. 20; Finnur Jónsson 1892, p. 45; O'Donoghue 2023).
- **Alliteration:** Each odd line carries two staves (*stuðlar*) matching the head stave (*höfuðstafr*) on the first stressed syllable (normally the first syllable) of the following even line (Finnur Jónsson 1892, p. 45; Sievers 1893, §60, p. 93; O'Donoghue 2023).
- **Internal rhyme:** Each odd line carries *skothending* (half rhyme, though *aðalhending* is also permitted by early skalds; Finnur Jónsson 1892, p. 28). Each even line carries *aðalhending* (full rhyme). The second rhyme falls on the second-to-last syllable (position 5) of the line (Finnur Jónsson 1892, p. 45; Frog 2023, pp. 20-21).
- **Early flexibility:** A missing rhyme in an odd line yields `close` rather than `does_not_fit` (Frog 2023, p. 23; Finnur Jónsson 1892, p. 28).

## Line Division, Fragments, and Verdicts

- **Given vs automatic line breaks:** When line breaks are supplied, the checker uses them as given. When no line breaks are supplied, it searches possible divisions within a fixed upper bound on work, enforces every line rule's stress and syllable limits (requiring at least one naturally stressed word per line), returns the best candidate, and marks it `division: chosen_by_wurda`. If multiple divisions are equally good, the result records that fact and how many tied.
- **Texts longer than one long line:** When Wurda chooses line breaks for `germanic_long_line` and the full text does not fit within one long line (with or without one added full line), the checker searches for the best bounded matching part and reports the remaining unmatched words under `unmatched_text`.
- **Automatic division safeguard (`division_not_given`):** Metres marked `require_line_breaks_for_fits = true` in their rule file (`germanic_long_line`, `fornyrdislag`, `malahattr`, `ljodahattr`), and any incomplete stanza when line breaks are not given, never answer `fits` from chosen line breaks. Instead, a matching division returns `cannot_tell` with reason code `division_not_given` and still shows the proposed line division.
- **Fragments:** A text shorter than a full stanza is checked line by line and marked as incomplete (`fragment = true`).
- **Four verdicts (no single score):**
  - `fits`: all required rules pass (assumptions such as pronoun promotion or `a` : `ǫ` may still be noted).
  - `close`: minor or historically attested deviations only (for example a missing *skothending* in an odd *dróttkvætt* line, or a single line missing an expected metrical count).
  - `does_not_fit`: required core rules (such as alliteration across paired lines, cadence, or even-line *aðalhending*) fail.
  - `cannot_tell`: insufficient information (for example empty input, too few words, or ambiguous unresolved text).

## Unopened Sources and Omitted Rules

The *dróttkvætt* rules come from the sources listed in the section above and in `data/metres/drottkvaett.toml` (Sievers 1893, Finnur Jónsson 1892, Frog 2023, O'Donoghue 2023, and Pettit 2023); Gade (1995) and Myrvoll (2016) were not consulted.

The following sources could not be legally opened during specification and are not cited for any rule in this document:

- **Kari Ellen Gade (1995), *The Structure of Old Norse Dróttkvætt Poetry* (Cornell University Press):** copyright-restricted, no legal open-access copy.
- **Klaus Johan Myrvoll (2016), "The Constitutive Features of the *dróttkvætt* Metre" (*Approaches to Nordic and Germanic Poetry*, University of Iceland Press, pp. 229-256):** copyright-restricted, no legal open-access copy.
- **Michael Schulte (2010), "Runes and metrics: On the metricity of the older runic inscriptions" (*Maal og Minne* 2010:1, pp. 45-67):** Novus OJS returned HTTP 404 on attempted direct fetches.
- **Snorri Sturluson, *Edda: Háttatal*, ed. Anthony Faulkes (2nd ed., Viking Society for Northern Research, 2007):** `vsnrweb-publications.org.uk` failed TLS handshake / returned HTTP 404. *Háttatal* 1 was verified instead via Sievers (1893, §60, p. 93).
- **Seiichi Suzuki (2014), *The Meters of Old Norse Eddic Poetry* (De Gruyter):** copyright-restricted monograph; only statements independently confirmed in Frog (2023, 2024) and Pettit (2023) are used.
- **Nelson Goering (2023), *Prosody in Medieval English and Norse* (British Academy / Oxford University Press):** publisher and OAPEN direct PDF downloads returned HTTP 403.

Rules intentionally omitted because no opened source confirmed their exact algorithmic form:

- Sievers type classification (`A`, `B`, `C`, `D`, `E`) for individual half-lines (out of scope).
- *Kviðuháttr*, *hrynhenda*, and other *Háttatal* variants (out of scope).
- Word-order and kenning well-formedness rules (out of scope).

## Test Text Editions and Licences

Texts used in `wurda-prosody` tests come from out-of-copyright public-domain editions or openly licensed CC BY sources. Pettit (2023) is licensed **CC BY-NC 4.0**, so it is cited for rules only and its Old Norse poem texts are not copied into the MPL-2.0 repository. Data from Rundata (ODbL) stays out of `wurda-prosody` and lives in `wurda` integration tests where the inscriptions pack is already used.

- **Old English lines (*Beowulf*, *Genesis*, *Phoenix*):** as quoted by Schipper (1910), §§18-35. Public domain.
- **Vǫluspá 3 (p. 1), Hávamál 77 (pp. 51-52), Hávamál 149 (p. 62), Atlamál 1 (p. 292):** Sophus Bugge (ed.), *Norrœn fornkvæði* (Christiania: P. T. Malling, 1867). Public domain.
- **Háttatal 1 (first half):** Eduard Sievers, *Altgermanische Metrik* (Halle: Max Niemeyer, 1893), §60, p. 93. Public domain.
- **Eggja stone (N KJ101), sections C-1 and C-2:** Edith Marold, "Vers oder nicht Vers?" (*Futhark* 2, 2011 [published 2012]), pp. 92-93. Open access via DiVA.
- **Karlevi stone (Öl 1):** Heather O'Donoghue, "The Karlevi runestone", *Manuscript and Text Cultures* 2(1) (2023), CC BY-SA 4.0, cross-checked against Sven Söderberg and Erik Brate, *Ölands runinskrifter* (1900-1906, public domain).
- **Rök stone (Ög 136), Theodoric stanza:** Jackie Nordström, "Rökstenen som visdomsdikt", *Arkiv för nordisk filologi* 138 (2023), pp. 17-18 (delayed open access via Lund University Open Journals; quoting the traditional reading established in Bugge 1910, p. 242 and Brate 1911, pp. 233-236, public domain).

## Chance Control Rates

`tests/chance.rs` runs a deterministic fixed-seed (`SplitMix64`) control suite containing no Rundata text. The Old Norse word pool comes strictly from the public-domain texts listed above, and the Proto-Germanic pool consists of reconstructed lexicon lemmas and common unstressed words. Every metre and mode must keep `fits` at or below 5%, except `germanic_long_line` with given line breaks, whose chance rates are recorded here:

| Metre | Language | Given line breaks (`fits`) | Chosen line breaks (`fits`) |
| --- | --- | --- | --- |
| `germanic_long_line` | `gem-pro` | 2+2 words: 17/100 (17%); 3+3 words: 23/100 (23%) | 0/240 (0/60 each for 4, 6, 8, 12 words) |
| `germanic_long_line` | `non` | 2+2 words: 15/100 (15%); 3+3 words: 27/100 (27%) | 0/100 (0%) |
| `germanic_long_line` | `ang` | 2+2 words: 35/100 (35%); 3+3 words: 42/100 (42%) | 0/400 (0%) |
| `fornyrdislag` | `non` | 1/100 (shuffled 0/40, random 1/60) | 0/100 (shuffled 0/40, random 0/60) |
| `malahattr` | `non` | 0/100 (shuffled 0/40, random 0/60) | 0/100 (shuffled 0/40, random 0/60) |
| `ljodahattr` | `non` | 3/100 (shuffled 3/40, random 0/60) | 0/100 (shuffled 0/40, random 0/60) |
| `galdralag` | `non` | 0/100 (shuffled 0/40, random 0/60) | 1/100 (shuffled 1/40, random 0/60) |
| `drottkvaett` | `non` | 0/100 (shuffled 0/40, random 0/60) | 0/100 (shuffled 0/40, random 0/60) |

## Bibliography

- **Brate, Erik (1911-1918).** *Östergötlands runinskrifter* (*Sveriges runinskrifter* 2). Stockholm: Kungl. Vitterhets Historie och Antikvitets Akademien. Public domain.
- **Bugge, Sophus (ed.) (1867).** *Norrœn fornkvæði*. Christiania: P. T. Malling. Public domain via Internet Archive: https://archive.org/details/norrnfornkviisl00eddagoog
- **Finnur Jónsson (1892).** *Stutt íslenzk bragfræði*. Copenhagen: S. L. Möller. Public domain via Internet Archive: https://archive.org/details/stuttslenzkbrag00jngoog
- **Frog (2023).** "Rhyme in *dróttkvætt*, from Old Germanic Inheritance to Contemporary Poetic Ecology I: Overview and Argument." *Studia Metrica et Poetica* 10(1): 7-35. DOI: https://doi.org/10.12697/smp.2023.10.1.01
- **Frog (2024).** "Rhyme in *dróttkvætt*, from Old Germanic Inheritance to Contemporary Poetic Ecology III: The Old Norse Poetic Ecology." *Studia Metrica et Poetica* 11(1): 7-43. DOI: https://doi.org/10.12697/smp.2024.11.1.01
- **Marold, Edith (2011 [published 2012]).** "Vers oder nicht Vers? Zum metrischen Charakter von Runeninschriften im älteren Futhark." *Futhark: International Journal of Runic Studies* 2: 63-102. Open access via DiVA: https://uu.diva-portal.org/smash/get/diva2:512971/FULLTEXT01.pdf
- **Nordström, Jackie (2023).** "Rökstenen som visdomsdikt: En vidareutveckling av standardtolkningen." *Arkiv för nordisk filologi* 138: 5-58. DOI: https://doi.org/10.63420/anf.v138i.27950
- **O'Donoghue, Heather (2023).** "The Karlevi runestone." *Manuscript and Text Cultures* 2(1). DOI: https://doi.org/10.56004/v2.1hod
- **Pettit, Edward (2023).** *The Poetic Edda: A Dual-Language Edition*. Cambridge: Open Book Publishers. DOI: https://doi.org/10.11647/OBP.0308 (CC BY-NC 4.0; cited for metrical rules only)
- **Sievers, Eduard (1893).** *Altgermanische Metrik*. Halle: Max Niemeyer. Public domain via Internet Archive: https://archive.org/details/altgermanischeme00sievuoft

The Old English pool holds words from quoted *Beowulf* lines, where many words share a stave, and a pronoun or preposition may be promoted. So a single Old English long line that fits says little on its own.
