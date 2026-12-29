package dev.harrix.hsk.ticktick

import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject
import java.io.IOException
import java.util.concurrent.TimeUnit

class TickTickApiException(
    message: String,
    val statusCode: Int = 0,
    cause: Throwable? = null,
) : Exception(message, cause)

data class TickTickProject(
    val id: String,
    val name: String,
)

data class TickTickBatchResult(
    val createdCount: Int,
    val failedTitle: String? = null,
    val errorMessage: String? = null,
) {
    val completed: Boolean
        get() = failedTitle == null && errorMessage == null
}

/** Minimal TickTick Open API client for listing projects and creating tasks. */
class TickTickApiClient(
    private val token: String,
    private val httpClient: OkHttpClient = defaultHttpClient(),
) {
    fun listProjects(): List<TickTickProject> {
        val payload = request("GET", "/project")
        val array = JSONArray(payload.ifBlank { "[]" })
        return (0 until array.length()).mapNotNull { index ->
            val item = array.optJSONObject(index) ?: return@mapNotNull null
            val id = item.optString("id").trim()
            if (id.isEmpty()) {
                null
            } else {
                TickTickProject(
                    id = id,
                    name = item.optString("name").trim(),
                )
            }
        }
    }

    fun resolveInboxProjectId(): String {
        val projects = listProjects()
        val inbox =
            projects.firstOrNull { project ->
                project.id.equals(INBOX_ID, ignoreCase = true) ||
                    project.name.equals("Inbox", ignoreCase = true) ||
                    project.name.equals("Входящие", ignoreCase = true)
            }
        return inbox?.id ?: INBOX_ID
    }

    fun createTask(
        title: String,
        projectId: String,
    ) {
        val cleaned = title.trim()
        if (cleaned.isEmpty()) {
            return
        }
        val body =
            JSONObject()
                .put("title", cleaned)
                .put("projectId", projectId)
                .toString()
        request("POST", "/task", body)
    }

    fun createTasks(
        titles: List<String>,
        onProgress: (created: Int, total: Int) -> Unit = { _, _ -> },
    ): TickTickBatchResult {
        val items = titles.map { it.trim() }.filter { it.isNotEmpty() }
        if (items.isEmpty()) {
            return TickTickBatchResult(createdCount = 0)
        }
        val projectId = resolveInboxProjectId()
        var created = 0
        onProgress(created, items.size)
        for (title in items) {
            try {
                createTask(title, projectId)
                created += 1
                onProgress(created, items.size)
            } catch (error: TickTickApiException) {
                return TickTickBatchResult(
                    createdCount = created,
                    failedTitle = title,
                    errorMessage = error.message,
                )
            }
        }
        return TickTickBatchResult(createdCount = created)
    }

    private fun request(
        method: String,
        path: String,
        jsonBody: String? = null,
    ): String {
        val builder =
            Request
                .Builder()
                .url(API_BASE + path)
                .header("Authorization", "Bearer $token")
                .header("Accept", "application/json")
        if (jsonBody != null) {
            builder.method(method, jsonBody.toRequestBody(JSON_MEDIA_TYPE))
        } else {
            builder.method(method, null)
        }
        return execute(builder.build())
    }

    private fun execute(request: Request): String {
        try {
            httpClient.newCall(request).execute().use { response ->
                val payload = response.body?.string().orEmpty()
                if (!response.isSuccessful) {
                    throw TickTickApiException(
                        message = httpErrorMessage(response.code),
                        statusCode = response.code,
                    )
                }
                return payload
            }
        } catch (error: IOException) {
            throw TickTickApiException("Could not reach TickTick", cause = error)
        }
    }

    private fun httpErrorMessage(statusCode: Int): String = when (statusCode) {
        401, 403 -> "TickTick API token is missing or invalid"
        404 -> "TickTick project was not found"
        else -> "TickTick request failed ($statusCode)"
    }

    companion object {
        const val API_BASE: String = "https://api.ticktick.com/open/v1"
        const val INBOX_ID: String = "inbox"
        private val JSON_MEDIA_TYPE = "application/json; charset=utf-8".toMediaType()
        private const val TIMEOUT_SEC = 30L

        fun defaultHttpClient(): OkHttpClient = OkHttpClient
            .Builder()
            .connectTimeout(TIMEOUT_SEC, TimeUnit.SECONDS)
            .readTimeout(TIMEOUT_SEC, TimeUnit.SECONDS)
            .writeTimeout(TIMEOUT_SEC, TimeUnit.SECONDS)
            .callTimeout(TIMEOUT_SEC, TimeUnit.SECONDS)
            .build()
    }
}
