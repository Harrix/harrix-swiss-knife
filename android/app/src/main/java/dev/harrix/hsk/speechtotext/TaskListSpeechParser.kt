package dev.harrix.hsk.speechtotext

/**
 * Splits a dictation transcript into tasks using spoken start/end markers.
 *
 * Matching is case-insensitive, ignores punctuation, and allows a one-letter
 * recognition error in longer marker words.
 */
object TaskListSpeechParser {
    const val DEFAULT_START_PHRASE: String = "Добавить задачу"
    const val DEFAULT_END_PHRASE: String = "Закончить задачу"

    data class ParsedTask(
        val text: String,
        val closed: Boolean,
    )

    data class Result(
        val tasks: List<ParsedTask>,
        val unmatched: List<String>,
    ) {
        val hasWarnings: Boolean
            get() = unmatched.isNotEmpty() || tasks.any { !it.closed }
    }

    fun parse(
        transcript: String,
        startPhrase: String = DEFAULT_START_PHRASE,
        endPhrase: String = DEFAULT_END_PHRASE,
    ): Result {
        val tokens = tokenize(transcript)
        val startTokens = tokenize(startPhrase).map { it.normalized }
        val endTokens = tokenize(endPhrase).map { it.normalized }
        if (tokens.isEmpty() || startTokens.isEmpty() || endTokens.isEmpty()) {
            val leftover = transcript.trim()
            return Result(
                tasks = emptyList(),
                unmatched = if (leftover.isEmpty()) emptyList() else listOf(leftover),
            )
        }

        val tasks = mutableListOf<ParsedTask>()
        val unmatched = mutableListOf<String>()
        var index = 0
        val pendingUnmatched = StringBuilder()

        fun flushUnmatched() {
            val text = pendingUnmatched.toString().trim()
            pendingUnmatched.clear()
            if (text.isNotEmpty()) {
                unmatched.add(text)
            }
        }

        while (index < tokens.size) {
            val startMatch = matchPhrase(tokens, index, startTokens)
            if (startMatch == null) {
                appendOriginal(pendingUnmatched, tokens[index].original)
                index += 1
                continue
            }
            flushUnmatched()
            val collected = collectTaskBody(tokens, startMatch, startTokens, endTokens)
            index = collected.nextIndex
            if (collected.text.isNotEmpty()) {
                tasks.add(ParsedTask(text = collected.text, closed = collected.closed))
            }
        }
        flushUnmatched()
        return Result(tasks = tasks, unmatched = unmatched)
    }

    private data class CollectedTask(
        val text: String,
        val closed: Boolean,
        val nextIndex: Int,
    )

    private fun collectTaskBody(
        tokens: List<Token>,
        startIndex: Int,
        startTokens: List<String>,
        endTokens: List<String>,
    ): CollectedTask {
        val body = StringBuilder()
        var index = startIndex
        var closed = false
        var collecting = true
        while (collecting && index < tokens.size) {
            val endMatch = matchPhrase(tokens, index, endTokens)
            val nestedStart = matchPhrase(tokens, index, startTokens)
            when {
                endMatch != null -> {
                    index = endMatch
                    closed = true
                    collecting = false
                }

                nestedStart != null -> collecting = false

                else -> {
                    appendOriginal(body, tokens[index].original)
                    index += 1
                }
            }
        }
        return CollectedTask(
            text = body.toString().trim(),
            closed = closed,
            nextIndex = index,
        )
    }

    private data class Token(
        val original: String,
        val normalized: String,
    )

    private fun tokenize(text: String): List<Token> {
        if (text.isBlank()) {
            return emptyList()
        }
        return WORD_REGEX
            .findAll(text)
            .map { match ->
                Token(
                    original = match.value,
                    normalized = normalizeWord(match.value),
                )
            }.filter { it.normalized.isNotEmpty() }
            .toList()
    }

    private fun matchPhrase(
        tokens: List<Token>,
        startIndex: Int,
        phrase: List<String>,
    ): Int? {
        if (startIndex >= tokens.size || phrase.isEmpty()) {
            return null
        }
        if (phrase.size == 1) {
            return if (wordsMatch(tokens[startIndex].normalized, phrase[0])) {
                startIndex + 1
            } else {
                null
            }
        }
        val joined = phrase.joinToString(separator = "")
        if (wordsMatch(tokens[startIndex].normalized, joined)) {
            return startIndex + 1
        }
        if (startIndex + phrase.size > tokens.size) {
            return null
        }
        for (offset in phrase.indices) {
            if (!wordsMatch(tokens[startIndex + offset].normalized, phrase[offset])) {
                return null
            }
        }
        return startIndex + phrase.size
    }

    private fun wordsMatch(
        actual: String,
        expected: String,
    ): Boolean {
        if (actual == expected) {
            return true
        }
        if (expected.length < MIN_FUZZY_LENGTH || actual.length < MIN_FUZZY_LENGTH) {
            return false
        }
        return levenshtein(actual, expected) <= 1
    }

    private fun normalizeWord(value: String): String = value
        .lowercase()
        .replace('ё', 'е')
        .filter { it.isLetterOrDigit() }

    private fun appendOriginal(
        builder: StringBuilder,
        word: String,
    ) {
        if (builder.isNotEmpty()) {
            builder.append(' ')
        }
        builder.append(word)
    }

    private fun levenshtein(
        left: String,
        right: String,
    ): Int {
        if (left == right) {
            return 0
        }
        if (left.isEmpty()) {
            return right.length
        }
        if (right.isEmpty()) {
            return left.length
        }
        val previous = IntArray(right.length + 1) { it }
        val current = IntArray(right.length + 1)
        for (i in left.indices) {
            current[0] = i + 1
            for (j in right.indices) {
                val cost = if (left[i] == right[j]) 0 else 1
                current[j + 1] =
                    minOf(
                        current[j] + 1,
                        previous[j + 1] + 1,
                        previous[j] + cost,
                    )
            }
            for (j in previous.indices) {
                previous[j] = current[j]
            }
        }
        return previous[right.length]
    }

    private val WORD_REGEX = Regex("[\\p{L}\\p{N}]+")
    private const val MIN_FUZZY_LENGTH = 4
}
