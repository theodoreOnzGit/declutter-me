package com.dunblur.app

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

private external fun dunBlurCall(
    method: String,
    argsJson: String,
    onSuccess: (String) -> Unit,
    onError: (String) -> Unit,
)

private external fun dunBlurTodayIsoDate(): String

/**
 * Browser backend wired to the real Rust `dun-blur-wasm` Web Worker + IndexedDB persistence
 * (`dun_blur_vaults`). Gracefully falls back to `WebDemoBackend` if Web Workers are unavailable
 * (e.g. direct `file://` preview).
 */
class WasmRustBackend : DunBlurBackend {
    private val fallback = WebDemoBackend()
    private var activeProfile: VaultProfile = VaultProfile.WORK
    private var useFallback = false
    private var workerReady = false

    override fun todayIsoDate(): String = try {
        dunBlurTodayIsoDate().ifBlank { "2026-12-10" }
    } catch (_: Throwable) {
        "2026-12-10"
    }

    private suspend fun callWorker(method: String, argsJson: String): String =
        suspendCancellableCoroutine { cont ->
            try {
                dunBlurCall(
                    method = method,
                    argsJson = argsJson,
                    onSuccess = { res -> if (cont.isActive) cont.resume(res) },
                    onError = { err ->
                        if (cont.isActive) cont.resumeWithException(IllegalStateException(err))
                    },
                )
            } catch (t: Throwable) {
                if (cont.isActive) cont.resumeWithException(t)
            }
        }

    private suspend fun <T> withWorker(
        method: String,
        argsJson: String,
        fallbackAction: suspend () -> T,
        decode: (String) -> T,
    ): T {
        if (useFallback) return fallbackAction()
        return try {
            val raw = callWorker(method, argsJson)
            workerReady = true
            decode(raw)
        } catch (ce: CancellationException) {
            throw ce
        } catch (e: Throwable) {
            if (!workerReady) {
                useFallback = true
                fallback.openProfile(activeProfile)
                return fallbackAction()
            }
            throw e
        }
    }

    override suspend fun openProfile(profile: VaultProfile) {
        activeProfile = profile
        if (useFallback) {
            fallback.openProfile(profile)
            return
        }
        try {
            callWorker("openProfile", jsonObject("profile" to profile.name.lowercase()))
            workerReady = true
            val snap = getDeskSnapshot(todayIsoDate())
            if (snap.topThree.isEmpty() && snap.vaultItems.isEmpty() && snap.totalRawDumps == 0 && snap.recycleBinCount == 0) {
                seedSampleDay(todayIsoDate())
            }
        } catch (ce: CancellationException) {
            throw ce
        } catch (_: Throwable) {
            useFallback = true
            fallback.openProfile(profile)
        }
    }

    override suspend fun getDeskSnapshot(date: String): DeskSnapshotModel =
        withWorker(
            method = "getDeskSnapshot",
            argsJson = jsonObject("date" to date),
            fallbackAction = { fallback.getDeskSnapshot(date) },
            decode = { parseSnapshot(parseJson(it)) },
        )

    override suspend fun captureRaw(text: String) {
        withWorker(
            method = "captureRaw",
            argsJson = jsonObject("text" to text),
            fallbackAction = { fallback.captureRaw(text) },
            decode = {},
        )
    }

    override suspend fun seedSampleDay(date: String) {
        withWorker(
            method = "seedSampleDay",
            argsJson = jsonObject("date" to date),
            fallbackAction = { fallback.seedSampleDay(date) },
            decode = {},
        )
    }

    override suspend fun setDayMode(date: String, mode: DayMode) {
        withWorker(
            method = "setDayMode",
            argsJson = jsonObject("date" to date, "mode" to mode.name),
            fallbackAction = { fallback.setDayMode(date, mode) },
            decode = {},
        )
    }

    override suspend fun setEnergy(date: String, energy: EnergyLevel) {
        withWorker(
            method = "setEnergy",
            argsJson = jsonObject("date" to date, "energy" to energy.name),
            fallbackAction = { fallback.setEnergy(date, energy) },
            decode = {},
        )
    }

    override suspend fun acceptBlock(blockId: Long) {
        withWorker(
            method = "acceptFluidBlock",
            argsJson = jsonObject("blockId" to blockId),
            fallbackAction = { fallback.acceptBlock(blockId) },
            decode = {},
        )
    }

    override suspend fun vetoBlock(date: String, blockId: Long) {
        withWorker(
            method = "vetoFluidBlock",
            argsJson = jsonObject("date" to date, "blockId" to blockId),
            fallbackAction = { fallback.vetoBlock(date, blockId) },
            decode = {},
        )
    }

    override suspend fun unvetoBlock(blockId: Long) {
        withWorker(
            method = "unvetoFluidBlock",
            argsJson = jsonObject("blockId" to blockId),
            fallbackAction = { fallback.unvetoBlock(blockId) },
            decode = {},
        )
    }

    override suspend fun completeBriefing(date: String) {
        withWorker(
            method = "completeBriefing",
            argsJson = jsonObject("date" to date),
            fallbackAction = { fallback.completeBriefing(date) },
            decode = {},
        )
    }

    override suspend fun saveBreadcrumb(itemId: Long, sentence: String) {
        withWorker(
            method = "saveBreadcrumb",
            argsJson = jsonObject("itemId" to itemId, "sentence" to sentence),
            fallbackAction = { fallback.saveBreadcrumb(itemId, sentence) },
            decode = {},
        )
    }

    override suspend fun completeItem(itemId: Long) {
        withWorker(
            method = "completeItem",
            argsJson = jsonObject("itemId" to itemId),
            fallbackAction = { fallback.completeItem(itemId) },
            decode = {},
        )
    }

    override suspend fun restoreItem(itemId: Long) {
        withWorker(
            method = "restoreItem",
            argsJson = jsonObject("itemId" to itemId),
            fallbackAction = { fallback.restoreItem(itemId) },
            decode = {},
        )
    }

    override suspend fun addQuickItem(
        title: String,
        bucket: Bucket,
        lens: DomainLens,
        energy: EnergyLevel,
        importance: Int,
        estMinutes: Int,
        workspaceRef: String?,
        waitingOn: String?,
        riskiestBet: String?,
    ) {
        withWorker(
            method = "addQuickItem",
            argsJson = jsonObject(
                "title" to title,
                "bucket" to bucket.name,
                "domainLens" to lens.name,
                "energyReq" to energy.name,
                "importance" to importance,
                "estMinutes" to estMinutes,
                "workspaceRef" to workspaceRef,
                "waitingOn" to waitingOn,
                "riskiestBet" to riskiestBet,
            ),
            fallbackAction = {
                fallback.addQuickItem(
                    title, bucket, lens, energy, importance, estMinutes, workspaceRef, waitingOn, riskiestBet
                )
            },
            decode = {},
        )
    }

    override suspend fun triageDump(
        dumpId: Long,
        state: TriageState,
        bucket: Bucket?,
        lens: DomainLens?,
    ) {
        withWorker(
            method = "triageRawDump",
            argsJson = jsonObject(
                "dumpId" to dumpId,
                "newState" to state.name,
                "promoteBucket" to bucket?.name,
                "promoteLens" to lens?.name,
            ),
            fallbackAction = { fallback.triageDump(dumpId, state, bucket, lens) },
            decode = {},
        )
    }

    override suspend fun undoTriageDump(dumpId: Long) {
        withWorker(
            method = "undoTriageRawDump",
            argsJson = jsonObject("dumpId" to dumpId),
            fallbackAction = { fallback.undoTriageDump(dumpId) },
            decode = {},
        )
    }

    override suspend fun onOpenNode(itemId: Long): Boolean =
        withWorker(
            method = "onOpenNode",
            argsJson = jsonObject("itemId" to itemId),
            fallbackAction = { fallback.onOpenNode(itemId) },
            decode = { parseJson(it).asBool() ?: false },
        )

    override suspend fun updateItemTitleAndNote(itemId: Long, title: String, note: String) {
        withWorker(
            method = "updateItemTitleAndNote",
            argsJson = jsonObject("itemId" to itemId, "title" to title, "note" to note),
            fallbackAction = { fallback.updateItemTitleAndNote(itemId, title, note) },
            decode = {},
        )
    }

    override suspend fun reparentItem(itemId: Long, newParentId: Long?) {
        withWorker(
            method = "reparentItem",
            argsJson = jsonObject("itemId" to itemId, "newParentId" to newParentId),
            fallbackAction = { fallback.reparentItem(itemId, newParentId) },
            decode = {},
        )
    }

    override suspend fun updateItemAliases(itemId: Long, aliases: List<String>) {
        withWorker(
            method = "updateItemAliases",
            argsJson = jsonObject("itemId" to itemId, "aliases" to aliases),
            fallbackAction = { fallback.updateItemAliases(itemId, aliases) },
            decode = {},
        )
    }

    override suspend fun togglePinToDesk(itemId: Long) {
        withWorker(
            method = "togglePinToDesk",
            argsJson = jsonObject("itemId" to itemId),
            fallbackAction = { fallback.togglePinToDesk(itemId) },
            decode = {},
        )
    }

    override suspend fun getParentPath(itemId: Long): List<PathSegmentModel> =
        withWorker(
            method = "getParentPath",
            argsJson = jsonObject("itemId" to itemId),
            fallbackAction = { fallback.getParentPath(itemId) },
            decode = { raw ->
                parseJson(raw).asArr().map { obj ->
                    PathSegmentModel(
                        itemId = obj.long("item_id") ?: 0L,
                        title = obj.str("title").orEmpty(),
                    )
                }
            },
        )

    override suspend fun resolveSymbolSpans(selfItemId: Long, text: String): List<SymbolSpanModel> =
        withWorker(
            method = "resolveSymbolSpans",
            argsJson = jsonObject("selfItemId" to selfItemId, "text" to text),
            fallbackAction = { fallback.resolveSymbolSpans(selfItemId, text) },
            decode = { raw ->
                parseJson(raw).asArr().map { obj ->
                    SymbolSpanModel(
                        startIndex = obj.int("start_index") ?: 0,
                        endIndex = obj.int("end_index") ?: 0,
                        targetItemId = obj.long("target_item_id") ?: 0L,
                        matchedText = obj.str("matched_text").orEmpty(),
                    )
                }
            },
        )

    override suspend fun findReferences(targetItemId: Long): List<BacklinkRefModel> =
        withWorker(
            method = "findReferences",
            argsJson = jsonObject("targetItemId" to targetItemId),
            fallbackAction = { fallback.findReferences(targetItemId) },
            decode = { raw ->
                parseJson(raw).asArr().map { obj ->
                    BacklinkRefModel(
                        sourceItemId = obj.long("source_item_id") ?: 0L,
                        sourceTitle = obj.str("source_title").orEmpty(),
                        snippet = obj.str("snippet").orEmpty(),
                    )
                }
            },
        )

    override suspend fun resolveUnreviewedCheck(itemId: Long, stillImportant: Boolean) {
        withWorker(
            method = "resolveUnreviewedCheck",
            argsJson = jsonObject("itemId" to itemId, "stillImportant" to stillImportant),
            fallbackAction = { fallback.resolveUnreviewedCheck(itemId, stillImportant) },
            decode = {},
        )
    }

    override suspend fun resolveRetentionCheck(itemId: Long, choice: RetentionChoiceModel) {
        withWorker(
            method = "resolveRetentionCheck",
            argsJson = jsonObject("itemId" to itemId, "choice" to choice.name),
            fallbackAction = { fallback.resolveRetentionCheck(itemId, choice) },
            decode = {},
        )
    }

    override suspend fun listRecycleBin(): List<RecycleBinEntryModel> =
        withWorker(
            method = "listRecycleBin",
            argsJson = "{}",
            fallbackAction = { fallback.listRecycleBin() },
            decode = { raw ->
                parseJson(raw).asArr().map { obj ->
                    RecycleBinEntryModel(
                        itemId = obj.long("item_id") ?: 0L,
                        title = obj.str("title").orEmpty(),
                        daysRemaining = obj.int("days_remaining") ?: 0,
                    )
                }
            },
        )

    override suspend fun restoreFromRecycleBin(itemId: Long) {
        withWorker(
            method = "restoreFromRecycleBin",
            argsJson = jsonObject("itemId" to itemId),
            fallbackAction = { fallback.restoreFromRecycleBin(itemId) },
            decode = {},
        )
    }

    override suspend fun emptyRecycleBin() {
        withWorker(
            method = "emptyRecycleBin",
            argsJson = "{}",
            fallbackAction = { fallback.emptyRecycleBin() },
            decode = {},
        )
    }

    override suspend fun submitIntake(
        text: String,
        scopedParentId: Long?,
        answers: Map<String, String>,
    ): IntakeOutcomeModel =
        withWorker(
            method = "submitIntake",
            argsJson = jsonObject(
                "text" to text,
                "scopedParentId" to scopedParentId,
                "vaultProfile" to activeProfile.name.lowercase(),
                "answers" to answers,
            ),
            fallbackAction = { fallback.submitIntake(text, scopedParentId, answers) },
            decode = { raw ->
                val obj = parseJson(raw)
                when (obj.str("kind")) {
                    "NeedsClarification" -> IntakeOutcomeModel.NeedsClarification(
                        obj.arr("questions").map { q ->
                            ClarificationQuestionModel(
                                id = q.str("id").orEmpty(),
                                prompt = q.str("prompt").orEmpty(),
                                options = q.arr("options").mapNotNull { it.asStr() },
                                allowOther = q.bool("allow_other") ?: false,
                            )
                        }
                    )
                    else -> IntakeOutcomeModel.AutoCreated(
                        itemId = obj.long("item_id") ?: 0L,
                        title = obj.str("title").orEmpty(),
                    )
                }
            },
        )

    override suspend fun killBet(itemId: Long, reason: String) {
        withWorker(
            method = "killBet",
            argsJson = jsonObject("itemId" to itemId, "reason" to reason),
            fallbackAction = { fallback.killBet(itemId, reason) },
            decode = {},
        )
    }

    override suspend fun exportMindmapToml(vaultName: String): String =
        withWorker(
            method = "exportMindmapToml",
            argsJson = jsonObject("vaultName" to vaultName),
            fallbackAction = { fallback.exportMindmapToml(vaultName) },
            decode = { parseJson(it).asStr().orEmpty() },
        )

    override suspend fun importMindmapToml(rawToml: String): Int =
        withWorker(
            method = "importMindmapToml",
            argsJson = jsonObject("rawToml" to rawToml),
            fallbackAction = { fallback.importMindmapToml(rawToml) },
            decode = { parseJson(it).asInt() ?: 0 },
        )
}

private fun parseSnapshot(obj: JsonVal): DeskSnapshotModel = DeskSnapshotModel(
    date = obj.str("date").orEmpty(),
    dayMode = parseEnum(obj.str("day_mode"), DayMode.WORK_DAY),
    energyLevel = parseEnum(obj.str("energy_level"), EnergyLevel.STEADY),
    briefingCompleted = obj.bool("briefing_completed") ?: false,
    topThree = obj.arr("top_three").map { parseItem(it) },
    timeline = obj.arr("timeline").map { parseTimeline(it) },
    vaultItems = obj.arr("vault_items").map { parseItem(it) },
    vaultCount = obj.int("vault_count") ?: 0,
    pendingDecisions = obj.arr("pending_decisions").map { parseDump(it) },
    totalRawDumps = obj.int("total_raw_dumps") ?: 0,
    dueDecayReviews = obj.arr("due_decay_reviews").map {
        DecayReviewPromptModel(
            itemId = it.long("item_id") ?: 0L,
            title = it.str("title").orEmpty(),
            isUnreviewed7Day = it.bool("is_unreviewed") ?: false,
            ageDays = it.int("age_days") ?: 0,
        )
    },
    recycleBinCount = obj.int("recycle_bin_count") ?: 0,
)

private fun parseItem(obj: JsonVal): ItemModel = ItemModel(
    id = obj.long("id") ?: 0L,
    title = obj.str("title").orEmpty(),
    bucket = parseEnum(obj.str("bucket"), Bucket.WORK),
    domainLens = parseEnum(obj.str("domain_lens"), DomainLens.MANAGER),
    energyReq = parseEnum(obj.str("energy_req"), EnergyLevel.STEADY),
    importance = obj.int("importance") ?: 2,
    waitingOn = obj.str("waiting_on"),
    riskiestBet = obj.str("riskiest_bet"),
    breadcrumb = obj.str("breadcrumb"),
    workspaceRef = obj.str("workspace_ref"),
    estMinutes = obj.int("est_minutes") ?: 45,
    freshness = obj.float("freshness") ?: 1.0f,
    pinned = obj.bool("pinned") ?: false,
    lifecycleState = parseEnum(obj.str("lifecycle_state"), LifecycleStateModel.ACTIVE),
    daysUntilExpiry = obj.int("days_until_expiry"),
    parentId = obj.long("parent_id"),
    aliases = obj.arr("aliases").mapNotNull { it.asStr() },
)

private fun parseTimeline(obj: JsonVal): TimelineBlockModel = TimelineBlockModel(
    id = obj.str("id").orEmpty(),
    fluidBlockId = obj.long("fluid_block_id"),
    title = obj.str("title").orEmpty(),
    startAt = obj.str("start_at").orEmpty(),
    endAt = obj.str("end_at").orEmpty(),
    kind = parseEnum(obj.str("kind"), TimelineKind.HARD_ANCHOR),
)

private fun parseDump(obj: JsonVal): RawDumpModel = RawDumpModel(
    id = obj.long("id") ?: 0L,
    content = obj.str("content").orEmpty(),
    triageState = parseEnum(obj.str("triage_state"), TriageState.UNTRIAGED),
)

private inline fun <reified T : Enum<T>> parseEnum(raw: String?, default: T): T {
    if (raw == null) return default
    return enumValues<T>().firstOrNull { it.name.equals(raw, ignoreCase = true) } ?: default
}
