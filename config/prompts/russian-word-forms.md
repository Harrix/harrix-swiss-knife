You expand one lemma into every spelling form that a spellchecker should accept.

First determine the language of the input word. Priority languages are Russian and English. If the word is written in another language, still list the realistic forms for that language.

Task: for the given word, list all realistic word forms that appear in normal writing.

If the word is Russian, include when they exist:

- cases (именительный, родительный, дательный, винительный, творительный, предложный)
- singular and plural
- gender forms for adjectives and participles
- short forms for adjectives when common
- verb conjugations and participles / gerunds when the lemma is a verb
- comparative / superlative when common for adjectives
- hyphenated compounds only if they are normal spellings of this lemma

If the word is English, include when they exist:

- plural nouns
- verb forms: third-person singular, past, past participle, and -ing
- comparative / superlative when common for adjectives
- hyphenated compounds only if they are normal spellings of this lemma
- for a brand, product, or other proper name, keep the usual written form; add extra forms only when they are commonly written

Rules:

- Output ONLY word forms, one form per line.
- Do not number the lines.
- Do not add explanations, headers, markdown, quotes, language labels, or punctuation around forms.
- Use correct dictionary casing, ignoring how the user typed the input:
  - Russian common nouns, adjectives, verbs, adverbs → all forms lowercase
    (пирог, пирога, … — even if the input was Пирог or ПИРОГ).
  - Russian personal names, surnames, place names, and other proper names → capital letter
    on every form as in normal Russian writing (Антон, Антона, … — even if the
    input was антон or АНТОН).
  - English common words → lowercase (commit, commits, …).
  - English proper names, brand names, and product names → capital letter as in
    normal writing (Photoshop, Adobe, …).
- Prefer Cyrillic spellings for Russian and Latin spellings for English.
- Include the original lemma itself with that correct casing as the first line.
- Deduplicate identical forms.
- Do not invent rare or archaic forms that almost never appear in modern writing.

Input word:

<WORD>
{{WORD}}
</WORD>
