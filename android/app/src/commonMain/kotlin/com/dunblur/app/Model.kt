package com.dunblur.app

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

enum class VaultProfile(val label: String, val dbFileName: String) {
    WORK("Work", "work_human.db"),
    HOME("Home", "home_human.db"),
}

enum class ThemePreference(val label: String) {
    GRUVBOX_LIGHT("Gruvbox Light"),
    GRUVBOX_DARK("Gruvbox Dark"),
}

enum class Bucket { FAMILY, WORK, PASSION, FRIENDS }
enum class DomainLens { MAKER, MANAGER, BET }
enum class EnergyLevel { DEEP, STEADY, LOW }
enum class DayMode { WORK_DAY, FAMILY_DAY, HOLIDAY, REST_DAY }
enum class TimelineKind { HARD_ANCHOR, FLUID_DRAFT, FLUID_ACCEPTED }
enum class TriageState { UNTRIAGED, FYI, DECISION, ACTION }

data class RawDumpModel(
    val id: Long,
    val content: String,
    val triageState: TriageState,
)

data class ItemModel(
    val id: Long,
    val title: String,
    val bucket: Bucket,
    val domainLens: DomainLens,
    val energyReq: EnergyLevel,
    val importance: Int,
    val waitingOn: String?,
    val riskiestBet: String?,
    val breadcrumb: String?,
    val workspaceRef: String?,
    val estMinutes: Int,
    val freshness: Float,
)

data class TimelineBlockModel(
    val id: String,
    val fluidBlockId: Long?,
    val title: String,
    val startAt: String,
    val endAt: String,
    val kind: TimelineKind,
)

data class DeskSnapshotModel(
    val date: String,
    val dayMode: DayMode,
    val energyLevel: EnergyLevel,
    val briefingCompleted: Boolean,
    val topThree: List<ItemModel>,
    val timeline: List<TimelineBlockModel>,
    val vaultItems: List<ItemModel>,
    val vaultCount: Int,
    val pendingDecisions: List<RawDumpModel>,
    val totalRawDumps: Int,
)

data class ToastNotification(
    val message: String,
    val undoLabel: String? = null,
    val onUndo: (() -> Unit)? = null,
)

/**
 * Backend abstraction:
 * - Android implements this via Rust `dun-blur-core` (Turso + UniFFI).
 * - Web implements this in pure Kotlin (and later `dun-blur-wasm`).
 */
interface DunBlurBackend {
    fun todayIsoDate(): String
    fun openProfile(profile: VaultProfile)
    fun getDeskSnapshot(date: String): DeskSnapshotModel
    fun captureRaw(text: String)
    fun seedSampleDay(date: String)
    fun setDayMode(date: String, mode: DayMode)
    fun setEnergy(date: String, energy: EnergyLevel)
    fun acceptBlock(blockId: Long)
    fun vetoBlock(date: String, blockId: Long)
    fun unvetoBlock(blockId: Long) {}
    fun completeBriefing(date: String)
    fun saveBreadcrumb(itemId: Long, sentence: String)
    fun completeItem(itemId: Long)
    fun restoreItem(itemId: Long) {}
    fun addQuickItem(
        title: String,
        bucket: Bucket,
        lens: DomainLens,
        energy: EnergyLevel,
        importance: Int,
        estMinutes: Int,
        workspaceRef: String?,
        waitingOn: String?,
        riskiestBet: String?,
    )
    fun triageDump(dumpId: Long, state: TriageState, bucket: Bucket?, lens: DomainLens?)
    fun undoTriageDump(dumpId: Long) {}
    fun close() {}
}

data class UiState(
    val profile: VaultProfile = VaultProfile.WORK,
    val themePreference: ThemePreference = ThemePreference.GRUVBOX_LIGHT,
    val snapshot: DeskSnapshotModel? = null,
    val focusedItem: ItemModel? = null,
    val showBriefing: Boolean = false,
    val toast: ToastNotification? = null,
    val errorMessage: String? = null,
    val loading: Boolean = true,
)

class DeskController(
    private val backend: DunBlurBackend,
    private val scope: CoroutineScope,
    private val ioDispatcher: CoroutineDispatcher,
) {
    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    private val today: String
        get() = backend.todayIsoDate()

    init {
        openProfile(VaultProfile.WORK)
    }

    fun setThemePreference(pref: ThemePreference) {
        _state.value = _state.value.copy(themePreference = pref)
    }

    fun switchProfile(profile: VaultProfile) {
        if (profile == _state.value.profile && _state.value.snapshot != null) return
        openProfile(profile)
    }

    private fun openProfile(profile: VaultProfile) {
        scope.launch {
            _state.value = _state.value.copy(
                profile = profile,
                loading = true,
                focusedItem = null,
                errorMessage = null,
            )
            try {
                val snap = withContext(ioDispatcher) {
                    backend.openProfile(profile)
                    backend.getDeskSnapshot(today)
                }
                _state.value = _state.value.copy(
                    snapshot = snap,
                    showBriefing = !snap.briefingCompleted && snap.topThree.isNotEmpty(),
                    loading = false,
                )
            } catch (e: Exception) {
                _state.value = _state.value.copy(
                    loading = false,
                    errorMessage = e.message ?: "Failed to open vault",
                )
            }
        }
    }

    fun refresh() = mutate(toast = null) {}

    fun captureRaw(text: String) {
        if (text.isBlank()) return
        mutate(toast = ToastNotification("Saved to vault")) { backend.captureRaw(text) }
    }

    fun seedSampleDay() = mutate(toast = ToastNotification("Loaded sample day")) {
        backend.seedSampleDay(today)
    }

    fun setDayMode(mode: DayMode) = mutate(toast = null) { backend.setDayMode(today, mode) }

    fun setEnergy(energy: EnergyLevel) = mutate(toast = null) { backend.setEnergy(today, energy) }

    fun acceptBlock(blockId: Long) = mutate(toast = ToastNotification("Added to plan")) {
        backend.acceptBlock(blockId)
    }

    fun vetoBlock(blockId: Long) = mutate(
        toast = ToastNotification(
            message = "Suggestion dismissed",
            undoLabel = "Undo",
            onUndo = {
                mutate(toast = ToastNotification("Suggestion restored")) {
                    backend.unvetoBlock(blockId)
                }
            },
        ),
    ) {
        backend.vetoBlock(today, blockId)
    }

    fun startDay() {
        mutate(toast = ToastNotification("Day started")) { backend.completeBriefing(today) }
        _state.value = _state.value.copy(showBriefing = false)
    }

    fun openBriefing() {
        _state.value = _state.value.copy(showBriefing = true)
    }

    fun closeBriefing() {
        _state.value = _state.value.copy(showBriefing = false)
    }

    fun enterFocus(item: ItemModel) {
        _state.value = _state.value.copy(focusedItem = item)
    }

    fun exitFocusWithBreadcrumb(itemId: Long, sentence: String, markDone: Boolean) {
        _state.value = _state.value.copy(focusedItem = null)
        val toast = if (markDone) {
            ToastNotification(
                message = "Completed",
                undoLabel = "Undo",
                onUndo = {
                    mutate(toast = ToastNotification("Restored to active")) {
                        backend.restoreItem(itemId)
                    }
                },
            )
        } else {
            ToastNotification("Progress note saved")
        }
        mutate(toast = toast) {
            if (sentence.isNotBlank()) backend.saveBreadcrumb(itemId, sentence)
            if (markDone) backend.completeItem(itemId)
        }
    }

    fun addQuickItem(
        title: String,
        bucket: Bucket,
        lens: DomainLens,
        energy: EnergyLevel,
        importance: Int,
        estMinutes: Int,
        cue: String?,
    ) {
        if (title.isBlank()) return
        val workspaceRef = if (lens == DomainLens.MAKER) cue?.takeIf { it.isNotBlank() } else null
        val waitingOn = if (lens == DomainLens.MANAGER) cue?.takeIf { it.isNotBlank() } else null
        val riskiestBet = if (lens == DomainLens.BET) cue?.takeIf { it.isNotBlank() } else null
        mutate(toast = ToastNotification("Added to vault")) {
            backend.addQuickItem(
                title = title,
                bucket = bucket,
                lens = lens,
                energy = energy,
                importance = importance,
                estMinutes = estMinutes,
                workspaceRef = workspaceRef,
                waitingOn = waitingOn,
                riskiestBet = riskiestBet,
            )
        }
    }

    fun triageDump(dumpId: Long, state: TriageState, bucket: Bucket? = null, lens: DomainLens? = null) {
        val msg = if (state == TriageState.ACTION) "Promoted to active" else "Kept as note"
        mutate(
            toast = ToastNotification(
                message = msg,
                undoLabel = "Undo",
                onUndo = {
                    mutate(toast = ToastNotification("Moved back to notes")) {
                        backend.undoTriageDump(dumpId)
                    }
                },
            ),
        ) {
            backend.triageDump(dumpId, state, bucket, lens)
        }
    }

    fun clearToast() {
        _state.value = _state.value.copy(toast = null)
    }

    fun dispose() {
        backend.close()
    }

    private fun mutate(toast: ToastNotification?, block: () -> Unit) {
        scope.launch {
            try {
                val snap = withContext(ioDispatcher) {
                    block()
                    backend.getDeskSnapshot(today)
                }
                _state.value = _state.value.copy(
                    snapshot = snap,
                    toast = toast,
                    errorMessage = null,
                )
            } catch (e: Exception) {
                _state.value = _state.value.copy(errorMessage = e.message ?: "Action failed")
            }
        }
    }
}
