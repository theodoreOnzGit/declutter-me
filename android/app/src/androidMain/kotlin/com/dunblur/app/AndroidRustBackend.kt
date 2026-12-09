package com.dunblur.app

import uniffi.dun_blur_ffi.DunBlurEngine
import uniffi.dun_blur_ffi.FfiBucket
import uniffi.dun_blur_ffi.FfiDayMode
import uniffi.dun_blur_ffi.FfiDeskSnapshot
import uniffi.dun_blur_ffi.FfiDomainLens
import uniffi.dun_blur_ffi.FfiEnergyLevel
import uniffi.dun_blur_ffi.FfiItem
import uniffi.dun_blur_ffi.FfiRawDump
import uniffi.dun_blur_ffi.FfiTimelineBlock
import uniffi.dun_blur_ffi.FfiTimelineKind
import uniffi.dun_blur_ffi.FfiTriageState
import java.io.File
import java.time.LocalDate

class AndroidRustBackend(private val filesDirPath: String) : DunBlurBackend {
    private var engine: DunBlurEngine? = null

    private fun requireEngine(): DunBlurEngine =
        engine ?: error("Vault engine is not open")

    override fun todayIsoDate(): String = LocalDate.now().toString()

    override fun openProfile(profile: VaultProfile) {
        engine?.close()
        val dbPath = File(filesDirPath, profile.dbFileName).absolutePath
        engine = DunBlurEngine.open(dbPath)
    }

    override fun getDeskSnapshot(date: String): DeskSnapshotModel =
        requireEngine().getDeskSnapshot(date).toModel()

    override fun captureRaw(text: String) {
        requireEngine().captureRaw(text)
    }

    override fun seedSampleDay(date: String) {
        requireEngine().seedSampleDay(date)
    }

    override fun setDayMode(date: String, mode: DayMode) {
        requireEngine().setDayMode(date, mode.toFfi())
    }

    override fun setEnergy(date: String, energy: EnergyLevel) {
        requireEngine().setEnergy(date, energy.toFfi())
    }

    override fun acceptBlock(blockId: Long) {
        requireEngine().acceptFluidBlock(blockId)
    }

    override fun vetoBlock(date: String, blockId: Long) {
        requireEngine().vetoFluidBlock(date, blockId)
    }

    override fun completeBriefing(date: String) {
        requireEngine().completeBriefing(date)
    }

    override fun saveBreadcrumb(itemId: Long, sentence: String) {
        requireEngine().saveBreadcrumb(itemId, sentence)
    }

    override fun completeItem(itemId: Long) {
        requireEngine().completeItem(itemId)
    }

    override fun restoreItem(itemId: Long) {
        requireEngine().setItemStatus(itemId, uniffi.dun_blur_ffi.FfiItemStatus.ACTIVE)
    }

    override fun addQuickItem(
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

    override fun triageDump(
        dumpId: Long,
        state: TriageState,
        bucket: Bucket?,
        lens: DomainLens?,
    ) {
        requireEngine().triageRawDump(dumpId, state.toFfi(), bucket?.toFfi(), lens?.toFfi())
    }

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
