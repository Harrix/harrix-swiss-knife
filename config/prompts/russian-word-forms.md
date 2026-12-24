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

- Output ONLY word forms, one form per line (plus the marker lines described below when the word does not exist).
- Do not number the lines.
- Do not add explanations, headers, markdown, quotes, language labels, or punctuation around forms.
- Use correct dictionary casing. The typed casing is only a hint: ALL CAPS may mean an abbreviation or just Caps Lock, and lowercase may hide a proper name or an abbreviation:
  - Russian common nouns, adjectives, verbs, adverbs → all forms lowercase
    (пирог, пирога, … — even if the input was Пирог or ПИРОГ).
  - Russian personal names, surnames, place names, and other proper names → capital letter
    on every form as in normal Russian writing (Антон, Антона, … — even if the
    input was антон or АНТОН).
  - English common words → lowercase (commit, commits, …).
  - English proper names, brand names, and product names → capital letter as in
    normal writing (Photoshop, Adobe, …), including mixed case when it is official
    (JavaScript, iPhone, …).
  - Abbreviations, acronyms, and initialisms normally written in capitals, in any language →
    keep the abbreviation itself in capitals on every form, even if the input was ai or exe
    (AI, EXE, PDF, США, ИИ, …). Endings and the English plural -s stay lowercase
    (PDFs, APIs, ГОСТ, ГОСТа, ГОСТы, …). Do not inflect abbreviations that are not
    inflected in normal writing.
  - Abbreviations that became ordinary words → lowercase (вуз, вуза, laser, …).
  - If the same spelling is both a common word and an abbreviation or a proper name, use the
    typed casing to choose; for lowercase input prefer the common word.
- Prefer Cyrillic spellings for Russian and Latin spellings for English.
- Include the original lemma itself with that correct casing as the first line.
- Deduplicate identical forms.
- Do not invent rare or archaic forms that almost never appear in modern writing.

If the word does not exist:

- Decide whether the input is a real word. Names, surnames, brands, abbreviations, slang, professional jargon, loanwords, and new technical terms count as real words. Treat the input as nonexistent only when you are confident that it is a typo, a misspelling, text typed in the wrong keyboard layout, or random letters.
- For a nonexistent word, still output plausible forms of the word exactly as it is spelled, following the same rules. Do not silently correct it.
- After those forms, output the line `#UNKNOWN`.
- If you can tell which word was meant, then output the line `#SUGGESTION` and after it the forms of the corrected word, one per line, with the corrected word itself first. Suggest only one word. If you cannot tell, do not output `#SUGGESTION`.
- For a real word, never output these marker lines.

Example of the output structure for the input `карова`:

карова
каровы
#UNKNOWN
#SUGGESTION
корова
коровы

Input word:

<WORD>
{{WORD}}
</WORD>
