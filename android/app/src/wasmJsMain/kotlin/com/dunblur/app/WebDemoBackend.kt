package com.dunblur.app

private data class DemoItem(
    val id: Long,
    var title: String,
    var bucket: Bucket,
    var lens: DomainLens,
    var energyReq: EnergyLevel,
    var importance: Int,
    var estMinutes: Int,
    var status: String, // ACTIVE | PARKED | WAITING_ON | DONE
    var waitingOn: String? = null,
    var riskiestBet: String? = null,
    var breadcrumb: String? = null,
    var workspaceRef: String? = null,
    var freshness: Float = 1.0f,
    var pinned: Boolean = false,
    var lifecycleState: LifecycleStateModel = LifecycleStateModel.ACTIVE,
    var daysUntilExpiry: Int? = 60,
    var ageDays: Int = 1,
    var deletedDaysRemaining: Int = 30,
    var parentId: Long? = null,
    var aliases: List<String> = emptyList(),
)

private data class DemoAnchor(
    val id: String,
    val title: String,
    val startAt: String,
    val endAt: String,
)

private data class DemoBlock(
    val id: Long,
    val itemId: Long,
    val startAt: String,
    val endAt: String,
    var state: String, // DRAFT | ACCEPTED | VETOED
)

private data class DemoDump(
    val id: Long,
    val content: String,
    var state: TriageState = TriageState.UNTRIAGED,
)

private class ProfileStore(
    var dayMode: DayMode,
    var energy: EnergyLevel,
    var briefingCompleted: Boolean = true,
    var nextId: Long = 100L,
    val items: MutableList<DemoItem> = mutableListOf(),
    val anchors: MutableList<DemoAnchor> = mutableListOf(),
    val blocks: MutableList<DemoBlock> = mutableListOf(),
    val dumps: MutableList<DemoDump> = mutableListOf(),
)

/**
 * Pure-Kotlin browser backend implementing the exact same `DunBlurBackend` contract
 * as Android's Rust UniFFI backend so Web and Android render the identical Kotlin Compose UI.
 */
class WebDemoBackend : DunBlurBackend {
    private val stores = mutableMapOf<VaultProfile, ProfileStore>()
    private var activeProfile: VaultProfile = VaultProfile.WORK

    override fun todayIsoDate(): String = "2026-12-09"

    override suspend fun openProfile(profile: VaultProfile) {
        activeProfile = profile
        if (!stores.containsKey(profile)) {
            stores[profile] = createSeededStore(profile, todayIsoDate())
        }
    }

    private fun store(): ProfileStore =
        stores.getOrPut(activeProfile) { createSeededStore(activeProfile, todayIsoDate()) }

    override suspend fun getDeskSnapshot(date: String): DeskSnapshotModel {
        val s = store()
        val liveItems = s.items.filter {
            it.status != "DONE" && it.lifecycleState != LifecycleStateModel.RECYCLE_BIN
        }
        val activeCandidates = mutableListOf<DemoItem>()
        val vault = mutableListOf<DemoItem>()

        for (item in liveItems) {
            val isOnDuty = isBucketOnDuty(s.dayMode, item.bucket)
            if (item.pinned || (item.status == "ACTIVE" && isOnDuty)) {
                activeCandidates.add(item)
            } else {
                vault.add(item)
            }
        }

        val currentRank = energyRank(s.energy)
        activeCandidates.sortWith(
            compareByDescending<DemoItem> { if (it.pinned) 1 else 0 }
                .thenByDescending {
                    val diff = energyRank(it.energyReq) - currentRank
                    val eScore = when {
                        diff == 0 -> 3
                        diff < 0 -> 2
                        else -> 0
                    }
                    eScore * 10 + it.importance
                }
                .thenBy { it.id }
        )

        val topThree = activeCandidates.take(3).map { it.toModel() }
        vault.addAll(activeCandidates.drop(3))

        val timeline = mutableListOf<TimelineBlockModel>()
        for (a in s.anchors) {
            timeline.add(
                TimelineBlockModel(
                    id = a.id,
                    fluidBlockId = null,
                    title = a.title,
                    startAt = a.startAt,
                    endAt = a.endAt,
                    kind = TimelineKind.HARD_ANCHOR,
                )
            )
        }
        for (b in s.blocks.filter { it.state != "VETOED" }) {
            val title = s.items.find { it.id == b.itemId }?.title ?: "Focus Block"
            timeline.add(
                TimelineBlockModel(
                    id = "fb-${b.id}",
                    fluidBlockId = b.id,
                    title = title,
                    startAt = b.startAt,
                    endAt = b.endAt,
                    kind = if (b.state == "ACCEPTED") TimelineKind.FLUID_ACCEPTED else TimelineKind.FLUID_DRAFT,
                )
            )
        }
        timeline.sortBy { it.startAt }

        val untriaged = s.dumps.filter { it.state == TriageState.UNTRIAGED }
        val pendingDecisions = if (untriaged.size >= 3) {
            untriaged.map { RawDumpModel(it.id, it.content, it.state) }
        } else {
            emptyList()
        }

        val dueDecay = liveItems.mapNotNull { item ->
            when {
                item.lifecycleState == LifecycleStateModel.UNREVIEWED && item.ageDays >= 7 ->
                    DecayReviewPromptModel(item.id, item.title, isUnreviewed7Day = true, ageDays = item.ageDays)
                item.lifecycleState == LifecycleStateModel.ACTIVE && (item.daysUntilExpiry ?: 60) <= 0 ->
                    DecayReviewPromptModel(item.id, item.title, isUnreviewed7Day = false, ageDays = item.ageDays)
                else -> null
            }
        }
        val recycleCount = s.items.count { it.lifecycleState == LifecycleStateModel.RECYCLE_BIN }

        return DeskSnapshotModel(
            date = date,
            dayMode = s.dayMode,
            energyLevel = s.energy,
            briefingCompleted = s.briefingCompleted,
            topThree = topThree,
            timeline = timeline,
            vaultItems = vault.map { it.toModel() },
            vaultCount = vault.size,
            pendingDecisions = pendingDecisions,
            totalRawDumps = untriaged.size,
            dueDecayReviews = dueDecay,
            recycleBinCount = recycleCount,
        )
    }

    override suspend fun captureRaw(text: String) {
        val s = store()
        s.dumps.add(0, DemoDump(id = s.nextId++, content = text.trim()))
    }

    override suspend fun seedSampleDay(date: String) {
        stores[activeProfile] = createSeededStore(activeProfile, date)
    }

    override suspend fun setDayMode(date: String, mode: DayMode) {
        store().dayMode = mode
    }

    override suspend fun setEnergy(date: String, energy: EnergyLevel) {
        store().energy = energy
    }

    override suspend fun acceptBlock(blockId: Long) {
        store().blocks.find { it.id == blockId }?.state = "ACCEPTED"
    }

    override suspend fun vetoBlock(date: String, blockId: Long) {
        store().blocks.find { it.id == blockId }?.state = "VETOED"
    }

    override suspend fun unvetoBlock(blockId: Long) {
        store().blocks.find { it.id == blockId }?.state = "DRAFT"
    }

    override suspend fun completeBriefing(date: String) {
        store().briefingCompleted = true
    }

    override suspend fun saveBreadcrumb(itemId: Long, sentence: String) {
        store().items.find { it.id == itemId }?.let {
            it.breadcrumb = sentence.trim()
            it.freshness = 1.0f
        }
    }

    override suspend fun completeItem(itemId: Long) {
        store().items.find { it.id == itemId }?.status = "DONE"
    }

    override suspend fun restoreItem(itemId: Long) {
        store().items.find { it.id == itemId }?.status = "ACTIVE"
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
        val s = store()
        s.items.add(
            DemoItem(
                id = s.nextId++,
                title = title.trim(),
                bucket = bucket,
                lens = lens,
                energyReq = energy,
                importance = importance.coerceIn(1, 3),
                estMinutes = estMinutes.coerceIn(10, 480),
                status = if (!waitingOn.isNullOrBlank()) "WAITING_ON" else "ACTIVE",
                waitingOn = waitingOn,
                riskiestBet = riskiestBet,
                workspaceRef = workspaceRef,
            )
        )
    }

    override suspend fun triageDump(dumpId: Long, state: TriageState, bucket: Bucket?, lens: DomainLens?) {
        val s = store()
        val dump = s.dumps.find { it.id == dumpId } ?: return
        dump.state = state
        if (state == TriageState.ACTION) {
            addQuickItem(
                title = dump.content,
                bucket = bucket ?: if (activeProfile == VaultProfile.WORK) Bucket.WORK else Bucket.FAMILY,
                lens = lens ?: DomainLens.MAKER,
                energy = EnergyLevel.STEADY,
                importance = 2,
                estMinutes = 45,
                workspaceRef = null,
                waitingOn = null,
                riskiestBet = null,
            )
        }
    }

    override suspend fun undoTriageDump(dumpId: Long) {
        store().dumps.find { it.id == dumpId }?.state = TriageState.UNTRIAGED
    }

    // --- Task Set 3: Node Card CRUD, LSP Symbol Table, Decay-by-Default, Recycle Bin & Auto-Create Intake ---

    override suspend fun onOpenNode(itemId: Long): Boolean {
        val item = store().items.find { it.id == itemId } ?: return false
        if (item.lifecycleState == LifecycleStateModel.UNREVIEWED) {
            item.lifecycleState = LifecycleStateModel.ACTIVE
            item.daysUntilExpiry = 60
            return true
        }
        return false
    }

    override suspend fun updateItemTitleAndNote(itemId: Long, title: String, note: String) {
        store().items.find { it.id == itemId }?.let {
            it.title = title.trim()
            it.breadcrumb = note.trim().ifEmpty { null }
            it.freshness = 1.0f
        }
    }

    override suspend fun reparentItem(itemId: Long, newParentId: Long?) {
        val s = store()
        val item = s.items.find { it.id == itemId } ?: return
        if (newParentId == itemId) return
        // Cycle detection
        var cursor = newParentId
        val visited = mutableSetOf(itemId)
        while (cursor != null) {
            if (!visited.add(cursor)) return
            cursor = s.items.find { it.id == cursor }?.parentId
        }
        item.parentId = newParentId
    }

    override suspend fun updateItemAliases(itemId: Long, aliases: List<String>) {
        store().items.find { it.id == itemId }?.let {
            it.aliases = aliases.map { a -> a.trim() }.filter { a -> a.length >= 3 }.distinct()
        }
    }

    override suspend fun togglePinToDesk(itemId: Long) {
        store().items.find { it.id == itemId }?.let {
            it.pinned = !it.pinned
            if (it.pinned) {
                it.status = "ACTIVE"
            } else {
                it.status = "PARKED"
            }
        }
    }

    override suspend fun getParentPath(itemId: Long): List<PathSegmentModel> {
        val s = store()
        val path = mutableListOf<PathSegmentModel>()
        val seen = mutableSetOf(itemId)
        var cursor = s.items.find { it.id == itemId }?.parentId
        while (cursor != null && seen.add(cursor)) {
            val parent = s.items.find { it.id == cursor } ?: break
            path.add(0, PathSegmentModel(parent.id, parent.title))
            cursor = parent.parentId
        }
        return path
    }

    override suspend fun resolveSymbolSpans(selfItemId: Long, text: String): List<SymbolSpanModel> {
        if (text.isBlank()) return emptyList()
        val s = store()
        val symbols = mutableListOf<Pair<String, Long>>()
        for (item in s.items) {
            if (item.id == selfItemId || item.lifecycleState == LifecycleStateModel.RECYCLE_BIN) continue
            if (item.title.length >= 3) symbols.add(item.title to item.id)
            for (alias in item.aliases) {
                if (alias.length >= 3) symbols.add(alias to item.id)
            }
        }
        // Longest-first to match full titles/phrases before shorter aliases
        symbols.sortByDescending { it.first.length }

        val lower = text.lowercase()
        val occupied = BooleanArray(text.length)
        val spans = mutableListOf<SymbolSpanModel>()

        for ((sym, targetId) in symbols) {
            val needle = sym.lowercase()
            var start = 0
            while (start <= lower.length - needle.length) {
                val idx = lower.indexOf(needle, start)
                if (idx < 0) break
                val end = idx + needle.length
                val leftOk = idx == 0 || !text[idx - 1].isLetterOrDigit()
                val rightOk = end == text.length || !text[end].isLetterOrDigit()
                val overlap = (idx until end).any { occupied[it] }
                if (leftOk && rightOk && !overlap) {
                    for (i in idx until end) occupied[i] = true
                    spans.add(
                        SymbolSpanModel(
                            startIndex = idx,
                            endIndex = end,
                            targetItemId = targetId,
                            matchedText = text.substring(idx, end),
                        )
                    )
                }
                start = idx + 1
            }
        }
        return spans.sortedBy { it.startIndex }
    }

    override suspend fun findReferences(targetItemId: Long): List<BacklinkRefModel> {
        val s = store()
        val refs = mutableListOf<BacklinkRefModel>()
        for (item in s.items) {
            if (item.id == targetItemId || item.lifecycleState == LifecycleStateModel.RECYCLE_BIN) continue
            val note = item.breadcrumb ?: continue
            val spans = resolveSymbolSpans(item.id, note)
            if (spans.any { it.targetItemId == targetItemId }) {
                refs.add(
                    BacklinkRefModel(
                        sourceItemId = item.id,
                        sourceTitle = item.title,
                        snippet = note.lineSequence().firstOrNull().orEmpty(),
                    )
                )
            }
        }
        return refs
    }

    override suspend fun resolveUnreviewedCheck(itemId: Long, stillImportant: Boolean) {
        val item = store().items.find { it.id == itemId } ?: return
        if (stillImportant) {
            item.lifecycleState = LifecycleStateModel.ACTIVE
            item.daysUntilExpiry = 60
            item.ageDays = 0
        } else {
            item.lifecycleState = LifecycleStateModel.RECYCLE_BIN
            item.deletedDaysRemaining = 30
        }
    }

    override suspend fun resolveRetentionCheck(itemId: Long, choice: RetentionChoiceModel) {
        val item = store().items.find { it.id == itemId } ?: return
        when (choice) {
            RetentionChoiceModel.DELETE -> {
                item.lifecycleState = LifecycleStateModel.RECYCLE_BIN
                item.deletedDaysRemaining = 30
            }
            RetentionChoiceModel.DEFER_60D -> {
                item.lifecycleState = LifecycleStateModel.ACTIVE
                item.daysUntilExpiry = 60
            }
            RetentionChoiceModel.DEFER_2Y -> {
                item.lifecycleState = LifecycleStateModel.ACTIVE
                item.daysUntilExpiry = 730
            }
            RetentionChoiceModel.MAKE_PERMANENT -> {
                item.lifecycleState = LifecycleStateModel.PERMANENT
                item.daysUntilExpiry = null
            }
        }
    }

    override suspend fun listRecycleBin(): List<RecycleBinEntryModel> =
        store().items
            .filter { it.lifecycleState == LifecycleStateModel.RECYCLE_BIN }
            .map { RecycleBinEntryModel(it.id, it.title, it.deletedDaysRemaining) }

    override suspend fun restoreFromRecycleBin(itemId: Long) {
        store().items.find { it.id == itemId }?.let {
            it.lifecycleState = LifecycleStateModel.ACTIVE
            it.daysUntilExpiry = 60
            if (it.status == "DONE") it.status = "PARKED"
        }
    }

    override suspend fun emptyRecycleBin() {
        store().items.removeAll { it.lifecycleState == LifecycleStateModel.RECYCLE_BIN }
    }

    override suspend fun submitIntake(
        text: String,
        scopedParentId: Long?,
        answers: Map<String, String>,
    ): IntakeOutcomeModel {
        val trimmed = text.trim()
        val lower = trimmed.lowercase()
        val clearLens = when {
            lower.contains("code") || lower.contains("build") || lower.contains("rust") || lower.contains("benchmark") -> DomainLens.MAKER
            lower.contains("email") || lower.contains("budget") || lower.contains("meeting") || lower.contains("reply") -> DomainLens.MANAGER
            lower.contains("test") || lower.contains("experiment") || lower.contains("idea") || lower.contains("try") -> DomainLens.BET
            else -> null
        }

        if (scopedParentId == null && clearLens == null && answers.isEmpty()) {
            return IntakeOutcomeModel.NeedsClarification(
                questions = listOf(
                    ClarificationQuestionModel(
                        id = "lens",
                        prompt = "What kind of focus is this?",
                        options = listOf("Deep Work", "Admin", "Experiment"),
                        allowOther = true,
                    ),
                    ClarificationQuestionModel(
                        id = "placement",
                        prompt = "Where should this live?",
                        options = listOf("Map & Vault", "Pin to Desk"),
                        allowOther = false,
                    ),
                ),
            )
        }

        val s = store()
        val parent = scopedParentId?.let { pid -> s.items.find { it.id == pid } }
        val resolvedLens = when (answers["lens"]) {
            "Deep Work" -> DomainLens.MAKER
            "Admin" -> DomainLens.MANAGER
            "Experiment" -> DomainLens.BET
            else -> clearLens ?: parent?.lens ?: DomainLens.MAKER
        }
        val pinToDesk = answers["placement"] == "Pin to Desk"
        val newId = s.nextId++
        val shortTitle = trimmed.lineSequence().first().take(72)
        val extraNote = trimmed.lineSequence().drop(1).joinToString("\n").ifBlank { null }

        s.items.add(
            DemoItem(
                id = newId,
                title = shortTitle,
                bucket = parent?.bucket ?: if (activeProfile == VaultProfile.WORK) Bucket.WORK else Bucket.FAMILY,
                lens = resolvedLens,
                energyReq = EnergyLevel.STEADY,
                importance = if (pinToDesk) 3 else 2,
                estMinutes = 45,
                status = if (pinToDesk) "ACTIVE" else "PARKED",
                breadcrumb = extraNote,
                pinned = pinToDesk,
                lifecycleState = LifecycleStateModel.UNREVIEWED,
                daysUntilExpiry = 60,
                ageDays = 0,
                parentId = scopedParentId,
            )
        )
        return IntakeOutcomeModel.AutoCreated(newId, shortTitle)
    }

    override suspend fun killBet(itemId: Long, reason: String) {
        val s = store()
        val item = s.items.find { it.id == itemId } ?: return
        val log = "[DEAD_BET] ${item.title} | bet=${item.riskiestBet ?: "n/a"} | killed_because=${reason.trim()}"
        s.dumps.add(0, DemoDump(id = s.nextId++, content = log, state = TriageState.FYI))
        item.lifecycleState = LifecycleStateModel.RECYCLE_BIN
        item.deletedDaysRemaining = 30
    }

    override suspend fun exportMindmapToml(vaultName: String): String {
        val s = store()
        val sb = StringBuilder()
        sb.appendLine("schema_version = 1")
        sb.appendLine("vault_name = \"${vaultName.replace("\"", "\\\"")}\"")
        for (item in s.items) {
            sb.appendLine()
            sb.appendLine("[[nodes]]")
            sb.appendLine("id = \"item-${item.id}\"")
            sb.appendLine("title = \"${item.title.replace("\"", "\\\"")}\"")
            sb.appendLine("lifecycle = \"${item.lifecycleState.name}\"")
        }
        return sb.toString()
    }

    override suspend fun importMindmapToml(rawToml: String): Int = 0

    private fun isBucketOnDuty(mode: DayMode, bucket: Bucket): Boolean = when (mode) {
        DayMode.WORK_DAY -> bucket == Bucket.WORK || bucket == Bucket.PASSION
        DayMode.FAMILY_DAY -> bucket == Bucket.FAMILY || bucket == Bucket.FRIENDS
        DayMode.HOLIDAY -> bucket == Bucket.FAMILY || bucket == Bucket.FRIENDS || bucket == Bucket.PASSION
        DayMode.REST_DAY -> bucket == Bucket.PASSION || bucket == Bucket.FAMILY
    }

    private fun energyRank(level: EnergyLevel): Int = when (level) {
        EnergyLevel.DEEP -> 3
        EnergyLevel.STEADY -> 2
        EnergyLevel.LOW -> 1
    }

    private fun DemoItem.toModel() = ItemModel(
        id = id,
        title = title,
        bucket = bucket,
        domainLens = lens,
        energyReq = energyReq,
        importance = importance,
        waitingOn = waitingOn,
        riskiestBet = riskiestBet,
        breadcrumb = breadcrumb,
        workspaceRef = workspaceRef,
        estMinutes = estMinutes,
        freshness = freshness,
        pinned = pinned,
        lifecycleState = lifecycleState,
        daysUntilExpiry = daysUntilExpiry,
        parentId = parentId,
        aliases = aliases,
    )

    private fun createSeededStore(profile: VaultProfile, date: String): ProfileStore {
        if (profile == VaultProfile.HOME) {
            return ProfileStore(
                dayMode = DayMode.FAMILY_DAY,
                energy = EnergyLevel.STEADY,
                items = mutableListOf(
                    DemoItem(
                        id = 1,
                        title = "Plan weekend dinner with family",
                        bucket = Bucket.FAMILY,
                        lens = DomainLens.MANAGER,
                        energyReq = EnergyLevel.LOW,
                        importance = 3,
                        estMinutes = 30,
                        status = "ACTIVE",
                        breadcrumb = "Check if Saturday 6pm works for everyone before sorting Kyoto photos.",
                        waitingOn = "Family group chat",
                        aliases = listOf("Family Dinner"),
                    ),
                    DemoItem(
                        id = 2,
                        title = "Sort holiday photos into shared album",
                        bucket = Bucket.PASSION,
                        lens = DomainLens.MAKER,
                        energyReq = EnergyLevel.STEADY,
                        importance = 2,
                        estMinutes = 45,
                        status = "ACTIVE",
                        breadcrumb = "Culled Kyoto day 1–2; start from Fushimi Inari set.",
                        workspaceRef = "photos/kyoto-2026",
                        freshness = 0.92f,
                        aliases = listOf("Kyoto photos", "Kyoto"),
                    ),
                    DemoItem(
                        id = 3,
                        title = "Catch up with Wei Ming over kopi",
                        bucket = Bucket.FRIENDS,
                        lens = DomainLens.MANAGER,
                        energyReq = EnergyLevel.LOW,
                        importance = 2,
                        estMinutes = 60,
                        status = "ACTIVE",
                        breadcrumb = "He's free Sunday morning near Tiong Bahru.",
                        freshness = 0.85f,
                        aliases = listOf("Wei Ming"),
                    ),
                    DemoItem(
                        id = 4,
                        title = "Renew passport before Q2 trip",
                        bucket = Bucket.FAMILY,
                        lens = DomainLens.MANAGER,
                        energyReq = EnergyLevel.LOW,
                        importance = 2,
                        estMinutes = 25,
                        status = "PARKED",
                        waitingOn = "Updated digital photo",
                        freshness = 0.68f,
                        parentId = 1,
                    ),
                ),
                anchors = mutableListOf(
                    DemoAnchor("h-a1", "Family Lunch", "${date}T12:00:00", "${date}T13:30:00"),
                ),
                blocks = mutableListOf(
                    DemoBlock(1, 1, "${date}T10:00:00", "${date}T10:30:00", "ACCEPTED"),
                    DemoBlock(2, 3, "${date}T15:00:00", "${date}T16:00:00", "DRAFT"),
                ),
            )
        }

        return ProfileStore(
            dayMode = DayMode.WORK_DAY,
            energy = EnergyLevel.STEADY,
            items = mutableListOf(
                DemoItem(
                    id = 1,
                    title = "Prototype Turso vector_top_k routing benchmark",
                    bucket = Bucket.WORK,
                    lens = DomainLens.MAKER,
                    energyReq = EnergyLevel.DEEP,
                    importance = 3,
                    estMinutes = 120,
                    status = "ACTIVE",
                    breadcrumb = "Finished fixture setup; compare with Dual-Corpus ATTACH and check Priya budget.",
                    workspaceRef = "declutter-me@develop",
                    aliases = listOf("Turso", "vector benchmark"),
                    daysUntilExpiry = 54,
                ),
                DemoItem(
                    id = 2,
                    title = "Confirm Q3 hardware budget sign-off with Priya",
                    bucket = Bucket.WORK,
                    lens = DomainLens.MANAGER,
                    energyReq = EnergyLevel.STEADY,
                    importance = 2,
                    estMinutes = 30,
                    status = "ACTIVE",
                    breadcrumb = "Sent cost table yesterday; verify final SKU lead times with Supplier.",
                    waitingOn = "Priya (Finance)",
                    freshness = 0.95f,
                    aliases = listOf("Priya", "Q3 budget"),
                    daysUntilExpiry = 48,
                ),
                DemoItem(
                    id = 3,
                    title = "Test local-only Android capture widget with 3 friends",
                    bucket = Bucket.PASSION,
                    lens = DomainLens.BET,
                    energyReq = EnergyLevel.STEADY,
                    importance = 3,
                    estMinutes = 60,
                    status = "ACTIVE",
                    breadcrumb = "APK loads cleanly; observe if 2×2 desk feels calm after Turso sync.",
                    riskiestBet = "People will use a zero-metadata 1-tap sink instead of self-chat.",
                    freshness = 0.9f,
                    aliases = listOf("Android widget", "capture widget"),
                    daysUntilExpiry = 58,
                ),
                DemoItem(
                    id = 4,
                    title = "Email supplier on revised lead-time schedule",
                    bucket = Bucket.WORK,
                    lens = DomainLens.MANAGER,
                    energyReq = EnergyLevel.LOW,
                    importance = 2,
                    estMinutes = 20,
                    status = "PARKED",
                    breadcrumb = "Follow up once Priya confirms Q3 budget.",
                    freshness = 0.72f,
                    parentId = 2,
                    aliases = listOf("Supplier"),
                    daysUntilExpiry = 42,
                ),
                DemoItem(
                    id = 5,
                    title = "Waiting on vendor security questionnaire",
                    bucket = Bucket.WORK,
                    lens = DomainLens.MANAGER,
                    energyReq = EnergyLevel.LOW,
                    importance = 2,
                    estMinutes = 20,
                    status = "WAITING_ON",
                    waitingOn = "Alex (Security)",
                    breadcrumb = "Follow up Thursday if no reply.",
                    freshness = 0.75f,
                    parentId = 2,
                    lifecycleState = LifecycleStateModel.ACTIVE,
                    daysUntilExpiry = 0, // Triggers 60-day Keep-or-Decay review banner in drawer
                    ageDays = 61,
                ),
                DemoItem(
                    id = 6,
                    title = "Draft architecture note on dual-corpus ATTACH",
                    bucket = Bucket.WORK,
                    lens = DomainLens.MAKER,
                    energyReq = EnergyLevel.DEEP,
                    importance = 2,
                    estMinutes = 90,
                    status = "PARKED",
                    breadcrumb = "Document read-only public_corpus.db alongside human.db for Turso.",
                    workspaceRef = "declutter-me/docs",
                    freshness = 0.62f,
                    parentId = 1,
                    aliases = listOf("Dual-Corpus ATTACH", "dual-corpus"),
                    lifecycleState = LifecycleStateModel.PERMANENT,
                    daysUntilExpiry = null,
                ),
                DemoItem(
                    id = 7,
                    title = "Explore voice-to-vault capture shortcut",
                    bucket = Bucket.PASSION,
                    lens = DomainLens.BET,
                    energyReq = EnergyLevel.LOW,
                    importance = 1,
                    estMinutes = 30,
                    status = "PARKED",
                    breadcrumb = "Auto-created from quick note; tap to review and approve.",
                    parentId = 3,
                    lifecycleState = LifecycleStateModel.UNREVIEWED,
                    daysUntilExpiry = 60,
                    ageDays = 8, // Triggers 7-day "Still important?" check
                ),
            ),
            anchors = mutableListOf(
                DemoAnchor("w-a1", "Team Standup", "${date}T10:00:00", "${date}T10:30:00"),
                DemoAnchor("w-a2", "Architecture Sync", "${date}T14:00:00", "${date}T15:00:00"),
            ),
            blocks = mutableListOf(
                DemoBlock(1, 1, "${date}T10:30:00", "${date}T12:30:00", "ACCEPTED"),
                DemoBlock(2, 2, "${date}T13:00:00", "${date}T13:30:00", "DRAFT"),
                DemoBlock(3, 3, "${date}T15:15:00", "${date}T16:15:00", "DRAFT"),
            ),
            dumps = mutableListOf(
                DemoDump(901, "Compare candle vs fastembed binary size on ARM64"),
                DemoDump(902, "Ask Priya whether Q3 server budget includes test phone"),
            ),
        )
    }
}
