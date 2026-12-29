package dev.harrix.hsk.speechtotext

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class TaskListSpeechParserTest {
    @Test
    fun parse_twoClosedTasks() {
        val result =
            TaskListSpeechParser.parse(
                "Добавить задачу купить молоко Закончить задачу " +
                    "Добавить задачу позвонить маме Закончить задачу",
            )
        assertEquals(listOf("купить молоко", "позвонить маме"), result.tasks.map { it.text })
        assertTrue(result.tasks.all { it.closed })
        assertTrue(result.unmatched.isEmpty())
    }

    @Test
    fun parse_ignoresCaseAndPunctuation() {
        val result =
            TaskListSpeechParser.parse(
                "добавить, задачу: купить хлеб. закончить задачу!",
            )
        assertEquals(listOf("купить хлеб"), result.tasks.map { it.text })
        assertTrue(result.tasks.single().closed)
    }

    @Test
    fun parse_allowsOneLetterMarkerError() {
        val result =
            TaskListSpeechParser.parse(
                "Добавит задачу проверить почту Закончить задачу",
            )
        assertEquals(listOf("проверить почту"), result.tasks.map { it.text })
    }

    @Test
    fun parse_unclosedTaskStopsAtNextStart() {
        val result =
            TaskListSpeechParser.parse(
                "Добавить задачу первая задача Добавить задачу вторая Закончить задачу",
            )
        assertEquals(listOf("первая задача", "вторая"), result.tasks.map { it.text })
        assertFalse(result.tasks[0].closed)
        assertTrue(result.tasks[1].closed)
        assertTrue(result.hasWarnings)
    }

    @Test
    fun parse_keepsUnmatchedPrefix() {
        val result =
            TaskListSpeechParser.parse(
                "просто текст Добавить задачу купить молоко Закончить задачу",
            )
        assertEquals(listOf("купить молоко"), result.tasks.map { it.text })
        assertEquals(listOf("просто текст"), result.unmatched)
    }

    @Test
    fun parse_emptyMarkersProduceNoTask() {
        val result =
            TaskListSpeechParser.parse(
                "Добавить задачу Закончить задачу Добавить задачу сделать зарядку Закончить задачу",
            )
        assertEquals(listOf("сделать зарядку"), result.tasks.map { it.text })
    }

    @Test
    fun parse_joinedMarkerToken() {
        val result =
            TaskListSpeechParser.parse(
                "Добавитьзадачу оплатить интернет Закончитьзадачу",
            )
        assertEquals(listOf("оплатить интернет"), result.tasks.map { it.text })
        assertTrue(result.tasks.single().closed)
    }
}
