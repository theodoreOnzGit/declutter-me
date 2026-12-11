package com.dunblur.app

import uniffi.dun_blur_ffi.DunBlurEngine
import uniffi.dun_blur_ffi.FfiBacklinkRef
import uniffi.dun_blur_ffi.FfiBucket
import uniffi.dun_blur_ffi.FfiClarificationQuestion
import uniffi.dun_blur_ffi.FfiDayMode
import uniffi.dun_blur_ffi.FfiDecayReviewPrompt
import uniffi.dun_blur_ffi.FfiDeskSnapshot
import uniffi.dun_blur_ffi.FfiDomainLens
import uniffi.dun_blur_ffi.FfiEnergyLevel
import uniffi.dun_blur_ffi.FfiIntakeOutcome
import uniffi.dun_blur_ffi.FfiItem
import uniffi.dun_blur_ffi.FfiLifecycleState
import uniffi.dun_blur_ffi.FfiPathSegment
import uniffi.dun_blur_ffi.FfiRawDump
import uniffi.dun_blur_ffi.FfiRecycleBinEntry
import uniffi.dun_blur_ffi.FfiRetentionChoice
import uniffi.dun_blur_ffi.FfiSymbolSpan
import uniffi.dun_blur_ffi.FfiTimelineBlock
import uniffi.dun_blur_ffi.FfiTimelineKind
import uniffi.dun_blur_ffi.FfiTriageState
import java.io.File
import java.time.LocalDate

class AndroidRustBackend(private val filesDirPath: String) : DunBlurBackend {
    private var engine: DunBlurEngine? = null
    private var activeProfile: VaultProfile = VaultProfile.WORK

    private fun requireEngine(): DunBlurEngine =
        engine ?: error("Vault engine is not open")

    override fun todayIsoDate(): String = LocalDate.now().toString()

    override suspend fun openProfile(profile: VaultProfile) {
        engine?.close()
        activeProfile = profile
        val dbPath = File(filesDirPath, profile.dbFileName).absolutePath
        engine = DunBlurEngine.open(dbPath)
    }

    override suspend fun getDeskSnapshot(date: String): DeskSnapshotModel =
        requireEngine().getDeskSnapshot(date).toModel()

    override suspend fun captureRaw(text: String) {
        requireEngine().captureRaw(text)
    }

    override suspend fun seedSampleDay(date: String) {
        requireEngine().seedSampleDay(date)
    }

    override suspend fun setDayMode(date: String, mode: DayMode) {
        requireEngine().setDayMode(date, mode.toFfi())
    }

    override suspend fun setEnergy(date: String, energy: EnergyLevel) {
        requireEngine().setEnergy(date, energy.toFfi())
    }

    override suspend fun acceptBlock(blockId: Long) {
        requireEngine().acceptFluidBlock(blockId)
    }

    override suspend fun vetoBlock(date: String, blockId: Long) {
        requireEngine().vetoFluidBlock(date, blockId)
    }

    override suspend fun unvetoBlock(blockId: Long) {
        requireEngine().unvetoFluidBlock(blockId)
    }

    override suspend fun completeBriefing(date: String) {
        requireEngine().completeBriefing(date)
    }

    override suspend fun saveBreadcrumb(itemId: Long, sentence: String) {
        requireEngine().saveBreadcrumb(itemId, sentence)
    }

    override suspend fun completeItem(itemId: Long) {
        requireEngine().completeItem(itemId)
    }

    override suspend fun restoreItem(itemId: Long) {
        requireEngine().setItemStatus(itemId, uniffi.dun_blur_ffi.FfiItemStatus.ACTIVE)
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
        requireEngine().addQuickItem(
            title = title,
            bucket = bucket.toFfi(),
            domainLens = lens.toFfi(),
            energyReq = energy.toFfi(),
            importance = importance,
            estMinutes = estMinutes,
            workspaceRef = workspaceRef,
            waitingOn = waitingOn,
            riskiestBet = riskiestBet,
        )
    }

    override suspend fun triageDump(
        dumpId: Long,
        state: TriageState,
        bucket: Bucket?,
        lens: DomainLens?,
    ) {
        requireEngine().triageRawDump(dumpId, state.toFfi(), bucket?.toFfi(), lens?.toFfi())
    }

    override suspend fun undoTriageDump(dumpId: Long) {
        requireEngine().undoTriageRawDump(dumpId)
    }

    override suspend fun onOpenNode(itemId: Long): Boolean =
        requireEngine().onOpenNode(itemId)

    override suspend fun updateItemTitleAndNote(itemId: Long, title: String, note: String) {
        requireEngine().updateItemTitleAndNote(itemId, title, note)
    }

    override suspend fun reparentItem(itemId: Long, newParentId: Long?) {
        requireEngine().reparentItem(itemId, newParentId)
    }

    override suspend fun updateItemAliases(itemId: Long, aliases: List<String>) {
        requireEngine().updateItemAliases(itemId, aliases)
    }

    override suspend fun togglePinToDesk(itemId: Long) {
        requireEngine().togglePinToDesk(itemId)
    }

    override suspend fun getParentPath(itemId: Long): List<PathSegmentModel> =
        requireEngine().getParentPath(itemId).map { it.toModel() }

    override suspend fun resolveSymbolSpans(selfItemId: Long, text: String): List<SymbolSpanModel> =
        requireEngine().resolveSymbolSpans(selfItemId, text).map { it.toModel() }

    override suspend fun findReferences(targetItemId: Long): List<BacklinkRefModel> =
        requireEngine().findReferences(targetItemId).map { it.toModel() }

    override suspend fun resolveUnreviewedCheck(itemId: Long, stillImportant: Boolean) {
        requireEngine().resolveUnreviewedCheck(itemId, stillImportant)
    }

    override suspend fun resolveRetentionCheck(itemId: Long, choice: RetentionChoiceModel) {
        requireEngine().resolveRetentionCheck(itemId, choice.toFfi())
    }

    override suspend fun listRecycleBin(): List<RecycleBinEntryModel> =
        requireEngine().listRecycleBin().map { it.toModel() }

    override suspend fun restoreFromRecycleBin(itemId: Long) {
        requireEngine().restoreFromRecycleBin(itemId)
    }

    override suspend fun emptyRecycleBin() {
        requireEngine().emptyRecycleBin()
    }

    override suspend fun submitIntake(
        text: String,
        scopedParentId: Long?,
        answers: Map<String, String>,
    ): IntakeOutcomeModel =
        requireEngine().submitIntake(
            text = text,
            scopedParentId = scopedParentId,
            vaultProfile = activeProfile.name.lowercase(),
            answers = answers,
        ).toModel()

    override suspend fun killBet(itemId: Long, reason: String) {
        requireEngine().killBet(itemId, reason)
    }

    override suspend fun exportMindmapToml(vaultName: String): String =
        requireEngine().exportMindmapToml(vaultName)

    override suspend fun importMindmapToml(rawToml: String): Int =
        requireEngine().importMindmapToml(rawToml).toInt()

    override fun close() {
        engine?.close()
        engine = null
    }
}

private fun FfiDeskSnapshot.toModel() = DeskSnapshotModel(
    date = date,
    dayMode = dayMode.toModel(),
    energyLevel = energyLevel.toModel(),
    briefingCompleted = briefingCompleted,
    topThree = topThree.map { it.toModel() },
    timeline = timeline.map { it.toModel() },
    vaultItems = vaultItems.map { it.toModel() },
    vaultCount = vaultCount.toInt(),
    pendingDecisions = pendingDecisions.map { it.toModel() },
    totalRawDumps = totalRawDumps.toInt(),
    dueDecayReviews = dueDecayReviews.map { it.toModel() },
    recycleBinCount = recycleBinCount.toInt(),
)

private fun FfiItem.toModel() = ItemModel(
    id = id,
    title = title,
    bucket = bucket.toModel(),
    domainLens = domainLens.toModel(),
    energyReq = energyReq.toModel(),
    importance = importance,
    waitingOn = waitingOn,
    riskiestBet = riskiestBet,
    breadcrumb = breadcrumb,
    workspaceRef = workspaceRef,
    estMinutes = estMinutes,
    freshness = freshness,
    pinned = pinned,
    lifecycleState = lifecycleState.toModel(),
    daysUntilExpiry = daysUntilExpiry,
    parentId = parentId,
    aliases = aliases,
)

private fun FfiTimelineBlock.toModel() = TimelineBlockModel(
    id = id,
    fluidBlockId = fluidBlockId,
    title = title,
    startAt = startAt,
    endAt = endAt,
    kind = kind.toModel(),
)

private fun FfiRawDump.toModel() = RawDumpModel(
    id = id,
    content = content,
    triageState = triageState.toModel(),
)

private fun FfiPathSegment.toModel() = PathSegmentModel(
    itemId = itemId,
    title = title,
)

private fun FfiSymbolSpan.toModel() = SymbolSpanModel(
    startIndex = startIndex.toInt(),
    endIndex = endIndex.toInt(),
    targetItemId = targetItemId,
    matchedText = matchedText,
)

private fun FfiBacklinkRef.toModel() = BacklinkRefModel(
    sourceItemId = sourceItemId,
    sourceTitle = sourceTitle,
    snippet = snippet,
)

private fun FfiDecayReviewPrompt.toModel() = DecayReviewPromptModel(
    itemId = itemId,
    title = title,
    isUnreviewed7Day = isUnreviewed,
    ageDays = ageDays,
)

private fun FfiRecycleBinEntry.toModel() = RecycleBinEntryModel(
    itemId = itemId,
    title = title,
    daysRemaining = daysRemaining,
)

private fun FfiClarificationQuestion.toModel() = ClarificationQuestionModel(
    id = id,
    prompt = prompt,
    options = options,
    allowOther = allowOther,
)

private fun FfiIntakeOutcome.toModel(): IntakeOutcomeModel = when (this) {
    is FfiIntakeOutcome.NeedsClarification ->
        IntakeOutcomeModel.NeedsClarification(questions.map { it.toModel() })
    is FfiIntakeOutcome.AutoCreated ->
        IntakeOutcomeModel.AutoCreated(itemId = itemId, title = title)
}

private fun FfiLifecycleState.toModel() = when (this) {
    FfiLifecycleState.UNREVIEWED -> LifecycleStateModel.UNREVIEWED
    FfiLifecycleState.ACTIVE -> LifecycleStateModel.ACTIVE
    FfiLifecycleState.PERMANENT -> LifecycleStateModel.PERMANENT
    FfiLifecycleState.RECYCLE_BIN -> LifecycleStateModel.RECYCLE_BIN
}

private fun RetentionChoiceModel.toFfi() = when (this) {
    RetentionChoiceModel.DELETE -> FfiRetentionChoice.DELETE
    RetentionChoiceModel.DEFER_60D -> FfiRetentionChoice.DEFER60_DAYS
    RetentionChoiceModel.DEFER_2Y -> FfiRetentionChoice.DEFER2_YEARS
    RetentionChoiceModel.MAKE_PERMANENT -> FfiRetentionChoice.MAKE_PERMANENT
}

private fun FfiBucket.toModel() = when (this) {
    FfiBucket.FAMILY -> Bucket.FAMILY
    FfiBucket.WORK -> Bucket.WORK
    FfiBucket.PASSION -> Bucket.PASSION
    FfiBucket.FRIENDS -> Bucket.FRIENDS
}

private fun Bucket.toFfi() = when (this) {
    Bucket.FAMILY -> FfiBucket.FAMILY
    Bucket.WORK -> FfiBucket.WORK
    Bucket.PASSION -> FfiBucket.PASSION
    Bucket.FRIENDS -> FfiBucket.FRIENDS
}

private fun FfiDomainLens.toModel() = when (this) {
    FfiDomainLens.MAKER -> DomainLens.MAKER
    FfiDomainLens.MANAGER -> DomainLens.MANAGER
    FfiDomainLens.BET -> DomainLens.BET
}

private fun DomainLens.toFfi() = when (this) {
    DomainLens.MAKER -> FfiDomainLens.MAKER
    DomainLens.MANAGER -> FfiDomainLens.MANAGER
    DomainLens.BET -> FfiDomainLens.BET
}

private fun FfiEnergyLevel.toModel() = when (this) {
    FfiEnergyLevel.DEEP -> EnergyLevel.DEEP
    FfiEnergyLevel.STEADY -> EnergyLevel.STEADY
    FfiEnergyLevel.LOW -> EnergyLevel.LOW
}

private fun EnergyLevel.toFfi() = when (this) {
    EnergyLevel.DEEP -> FfiEnergyLevel.DEEP
    EnergyLevel.STEADY -> FfiEnergyLevel.STEADY
    EnergyLevel.LOW -> FfiEnergyLevel.LOW
}

private fun FfiDayMode.toModel() = when (this) {
    FfiDayMode.WORK_DAY -> DayMode.WORK_DAY
    FfiDayMode.FAMILY_DAY -> DayMode.FAMILY_DAY
    FfiDayMode.HOLIDAY -> DayMode.HOLIDAY
    FfiDayMode.REST_DAY -> DayMode.REST_DAY
}

private fun DayMode.toFfi() = when (this) {
    DayMode.WORK_DAY -> FfiDayMode.WORK_DAY
    DayMode.FAMILY_DAY -> FfiDayMode.FAMILY_DAY
    DayMode.HOLIDAY -> FfiDayMode.HOLIDAY
    DayMode.REST_DAY -> FfiDayMode.REST_DAY
}

private fun FfiTimelineKind.toModel() = when (this) {
    FfiTimelineKind.HARD_ANCHOR -> TimelineKind.HARD_ANCHOR
    FfiTimelineKind.FLUID_DRAFT -> TimelineKind.FLUID_DRAFT
    FfiTimelineKind.FLUID_ACCEPTED -> TimelineKind.FLUID_ACCEPTED
}

private fun FfiTriageState.toModel() = when (this) {
    FfiTriageState.UNTRIAGED -> TriageState.UNTRIAGED
    FfiTriageState.FYI -> TriageState.FYI
    FfiTriageState.DECISION -> TriageState.DECISION
    FfiTriageState.ACTION -> TriageState.ACTION
}

private fun TriageState.toFfi() = when (this) {
    TriageState.UNTRIAGED -> FfiTriageState.UNTRIAGED
    TriageState.FYI -> FfiTriageState.FYI
    TriageState.DECISION -> FfiTriageState.DECISION
    TriageState.ACTION -> FfiTriageState.ACTION
}
