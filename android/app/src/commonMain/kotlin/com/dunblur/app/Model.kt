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
enum class LifecycleStateModel { UNREVIEWED, ACTIVE, PERMANENT, RECYCLE_BIN }
enum class RetentionChoiceModel { DELETE, DEFER_60D, DEFER_2Y, MAKE_PERMANENT }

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
    val pinned: Boolean = false,
    val lifecycleState: LifecycleStateModel = LifecycleStateModel.ACTIVE,
    val daysUntilExpiry: Int? = 60,
    val parentId: Long? = null,
    val aliases: List<String> = emptyList(),
)

data class TimelineBlockModel(
    val id: String,
    val fluidBlockId: Long?,
    val title: String,
    val startAt: String,
    val endAt: String,
    val kind: TimelineKind,
)

data class PathSegmentModel(
    val itemId: Long,
    val title: String,
)

data class SymbolSpanModel(
    val startIndex: Int,
    val endIndex: Int,
    val targetItemId: Long,
    val matchedText: String,
)

data class BacklinkRefModel(
    val sourceItemId: Long,
    val sourceTitle: String,
    val snippet: String,
)

data class DecayReviewPromptModel(
    val itemId: Long,
    val title: String,
    val isUnreviewed7Day: Boolean,
    val ageDays: Int,
)

data class RecycleBinEntryModel(
    val itemId: Long,
    val title: String,
    val daysRemaining: Int,
)

data class ClarificationQuestionModel(
    val id: String,
    val prompt: String,
    val options: List<String>,
    val allowOther: Boolean,
)

sealed interface IntakeOutcomeModel {
    data class NeedsClarification(val questions: List<ClarificationQuestionModel>) : IntakeOutcomeModel
    data class AutoCreated(val itemId: Long, val title: String) : IntakeOutcomeModel
}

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
    val dueDecayReviews: List<DecayReviewPromptModel> = emptyList(),
    val recycleBinCount: Int = 0,
)

data class ToastNotification(
    val message: String,
    val undoLabel: String? = null,
    val onUndo: (() -> Unit)? = null,
)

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

    // Task Set 3: Node Card CRUD, LSP Symbol Table, Decay-by-Default, Recycle Bin & Auto-Create Intake
    fun onOpenNode(itemId: Long): Boolean = false
    fun updateItemTitleAndNote(itemId: Long, title: String, note: String) {}
    fun reparentItem(itemId: Long, newParentId: Long?) {}
    fun updateItemAliases(itemId: Long, aliases: List<String>) {}
    fun togglePinToDesk(itemId: Long) {}
    fun getParentPath(itemId: Long): List<PathSegmentModel> = emptyList()
    fun resolveSymbolSpans(selfItemId: Long, text: String): List<SymbolSpanModel> = emptyList()
    fun findReferences(targetItemId: Long): List<BacklinkRefModel> = emptyList()
    fun resolveUnreviewedCheck(itemId: Long, stillImportant: Boolean) {}
    fun resolveRetentionCheck(itemId: Long, choice: RetentionChoiceModel) {}
    fun listRecycleBin(): List<RecycleBinEntryModel> = emptyList()
    fun restoreFromRecycleBin(itemId: Long) {}
    fun emptyRecycleBin() {}
    fun submitIntake(
        text: String,
        scopedParentId: Long?,
        answers: Map<String, String>,
    ): IntakeOutcomeModel = IntakeOutcomeModel.AutoCreated(0L, text)

    fun close() {}
}

data class NodeCardState(
    val item: ItemModel,
    val parentPath: List<PathSegmentModel>,
    val symbolSpans: List<SymbolSpanModel>,
    val backlinks: List<BacklinkRefModel>,
)

data class UiState(
    val profile: VaultProfile = VaultProfile.WORK,
    val themePreference: ThemePreference = ThemePreference.GRUVBOX_LIGHT,
    val snapshot: DeskSnapshotModel? = null,
    val focusedItem: ItemModel? = null,
    val nodeHistory: List<Long> = emptyList(),
    val historyIndex: Int = -1,
    val activeNodeCard: NodeCardState? = null,
    val recycleBin: List<RecycleBinEntryModel> = emptyList(),
    val showBriefing: Boolean = false,
    val toast: ToastNotification? = null,
    val errorMessage: String? = null,
    val loading: Boolean = true,
) {
    val canGoBack: Boolean get() = historyIndex > 0
    val canGoForward: Boolean get() = historyIndex >= 0 && historyIndex < nodeHistory.lastIndex
}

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
                activeNodeCard = null,
                nodeHistory = emptyList(),
                historyIndex = -1,
                errorMessage = null,
            )
            try {
                val (snap, bin) = withContext(ioDispatcher) {
                    backend.openProfile(profile)
                    backend.getDeskSnapshot(today) to backend.listRecycleBin()
                }
                _state.value = _state.value.copy(
                    snapshot = snap,
                    recycleBin = bin,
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
        _state.value = _state.value.copy(focusedItem = item, activeNodeCard = null)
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

    // --- Node Card & Browser-Style ← / → History Stack (#32, #33) ---

    fun openNodeCard(itemId: Long) {
        val current = _state.value
        val truncated = if (current.historyIndex >= 0) {
            current.nodeHistory.take(current.historyIndex + 1)
        } else {
            emptyList()
        }
        val nextHistory = if (truncated.lastOrNull() == itemId) truncated else truncated + itemId
        loadNodeCardAt(nextHistory, nextHistory.lastIndex)
    }

    fun navigateBack() {
        val cur = _state.value
        if (!cur.canGoBack) return
        loadNodeCardAt(cur.nodeHistory, cur.historyIndex - 1)
    }

    fun navigateForward() {
        val cur = _state.value
        if (!cur.canGoForward) return
        loadNodeCardAt(cur.nodeHistory, cur.historyIndex + 1)
    }

    fun closeNodeCard() {
        _state.value = _state.value.copy(
            activeNodeCard = null,
            nodeHistory = emptyList(),
            historyIndex = -1,
        )
    }

    private fun loadNodeCardAt(history: List<Long>, index: Int) {
        val targetId = history.getOrNull(index) ?: return
        scope.launch {
            try {
                val (snap, cardState, bin) = withContext(ioDispatcher) {
                    backend.onOpenNode(targetId) // Passive approval if UNREVIEWED
                    val s = backend.getDeskSnapshot(today)
                    val card = buildNodeCardState(s, targetId)
                    Triple(s, card, backend.listRecycleBin())
                }
                _state.value = _state.value.copy(
                    snapshot = snap,
                    recycleBin = bin,
                    nodeHistory = history,
                    historyIndex = index,
                    activeNodeCard = cardState,
                    focusedItem = null,
                )
            } catch (e: Exception) {
                _state.value = _state.value.copy(errorMessage = e.message ?: "Failed to open node")
            }
        }
    }

    private fun buildNodeCardState(snap: DeskSnapshotModel, itemId: Long): NodeCardState? {
        val item = (snap.topThree + snap.vaultItems).find { it.id == itemId } ?: return null
        val path = backend.getParentPath(itemId)
        val spans = backend.resolveSymbolSpans(itemId, item.breadcrumb.orEmpty())
        val backlinks = backend.findReferences(itemId)
        return NodeCardState(item, path, spans, backlinks)
    }

    fun saveNodeTitleAndNote(itemId: Long, title: String, note: String) {
        if (title.isBlank()) return
        mutate(toast = null) {
            backend.updateItemTitleAndNote(itemId, title, note)
        }
    }

    fun reparentNode(itemId: Long, newParentId: Long?) {
        mutate(toast = ToastNotification("Parent updated")) {
            backend.reparentItem(itemId, newParentId)
        }
    }

    fun updateNodeAliases(itemId: Long, aliases: List<String>) {
        mutate(toast = ToastNotification("Aliases saved")) {
            backend.updateItemAliases(itemId, aliases)
        }
    }

    fun togglePinToDesk(itemId: Long) {
        mutate(toast = ToastNotification("Placement updated")) {
            backend.togglePinToDesk(itemId)
        }
    }

    fun resolveRetention(itemId: Long, choice: RetentionChoiceModel) {
        val toast = when (choice) {
            RetentionChoiceModel.DELETE -> ToastNotification(
                message = "Moved to Recycle Bin",
                undoLabel = "Undo",
                onUndo = { restoreFromRecycleBin(itemId) },
            )
            RetentionChoiceModel.DEFER_60D -> ToastNotification("Deferred 60 days")
            RetentionChoiceModel.DEFER_2Y -> ToastNotification("Deferred 2 years")
            RetentionChoiceModel.MAKE_PERMANENT -> ToastNotification("Marked Permanent")
        }
        if (choice == RetentionChoiceModel.DELETE && _state.value.activeNodeCard?.item?.id == itemId) {
            _state.value = _state.value.copy(activeNodeCard = null)
        }
        mutate(toast = toast) {
            backend.resolveRetentionCheck(itemId, choice)
        }
    }

    fun resolveUnreviewed(itemId: Long, stillImportant: Boolean) {
        val toast = if (stillImportant) {
            ToastNotification("Kept for 60 days")
        } else {
            ToastNotification(
                message = "Moved to Recycle Bin",
                undoLabel = "Undo",
                onUndo = { restoreFromRecycleBin(itemId) },
            )
        }
        mutate(toast = toast) {
            backend.resolveUnreviewedCheck(itemId, stillImportant)
        }
    }

    fun restoreFromRecycleBin(itemId: Long) {
        mutate(toast = ToastNotification("Restored from Recycle Bin")) {
            backend.restoreFromRecycleBin(itemId)
        }
    }

    fun emptyRecycleBin() {
        mutate(toast = ToastNotification("Recycle Bin emptied")) {
            backend.emptyRecycleBin()
        }
    }

    // --- Phase 1 Auto-Create Intake Pipeline (#27) ---

    suspend fun submitIntake(
        text: String,
        scopedParentId: Long?,
        answers: Map<String, String>,
    ): IntakeOutcomeModel {
        val outcome = withContext(ioDispatcher) {
            backend.submitIntake(text, scopedParentId, answers)
        }
        if (outcome is IntakeOutcomeModel.AutoCreated) {
            val (snap, bin) = withContext(ioDispatcher) {
                backend.getDeskSnapshot(today) to backend.listRecycleBin()
            }
            _state.value = _state.value.copy(
                snapshot = snap,
                recycleBin = bin,
                toast = ToastNotification("Added to map (unreviewed)"),
            )
        }
        return outcome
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
                val activeId = _state.value.activeNodeCard?.item?.id
                val (snap, updatedCard, bin) = withContext(ioDispatcher) {
                    block()
                    val s = backend.getDeskSnapshot(today)
                    val card = activeId?.let { buildNodeCardState(s, it) }
                    Triple(s, card, backend.listRecycleBin())
                }
                _state.value = _state.value.copy(
                    snapshot = snap,
                    activeNodeCard = updatedCard,
                    recycleBin = bin,
                    toast = toast,
                    errorMessage = null,
                )
            } catch (e: Exception) {
                _state.value = _state.value.copy(errorMessage = e.message ?: "Action failed")
            }
        }
    }
}
