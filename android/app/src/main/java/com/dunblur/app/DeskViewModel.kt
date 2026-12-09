package com.dunblur.app

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.dun_blur_ffi.DunBlurEngine
import uniffi.dun_blur_ffi.FfiBucket
import uniffi.dun_blur_ffi.FfiDayMode
import uniffi.dun_blur_ffi.FfiDeskSnapshot
import uniffi.dun_blur_ffi.FfiDomainLens
import uniffi.dun_blur_ffi.FfiEnergyLevel
import uniffi.dun_blur_ffi.FfiItem
import uniffi.dun_blur_ffi.FfiTriageState
import java.io.File
import java.time.LocalDate

enum class VaultProfile(val label: String, val dbFileName: String) {
    WORK("Work", "work_human.db"),
    HOME("Home", "home_human.db"),
}

enum class ThemePreference(val label: String) {
    LIGHT("Light"),
    DARK("Dark"),
    SYSTEM("System"),
}

data class UiState(
    val profile: VaultProfile = VaultProfile.WORK,
    val themePreference: ThemePreference = ThemePreference.LIGHT,
    val snapshot: FfiDeskSnapshot? = null,
    val focusedItem: FfiItem? = null,
    val showBriefing: Boolean = false,
    val toastMessage: String? = null,
    val errorMessage: String? = null,
    val loading: Boolean = true,
)

class DeskViewModel(private val filesDirPath: String) : ViewModel() {
    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    private var engine: DunBlurEngine? = null
    private val today: String
        get() = LocalDate.now().toString()

    init {
        openProfile(VaultProfile.WORK)
    }

    fun setThemePreference(pref: ThemePreference) {
        _state.value = _state.value.copy(themePreference = pref)
    }

    fun switchProfile(profile: VaultProfile) {
        if (profile == _state.value.profile && engine != null) return
        openProfile(profile)
    }

    private fun openProfile(profile: VaultProfile) {
        viewModelScope.launch {
            _state.value = _state.value.copy(
                profile = profile,
                loading = true,
                focusedItem = null,
                errorMessage = null,
            )
            try {
                val snap = withContext(Dispatchers.IO) {
                    engine?.close()
                    val dbPath = File(filesDirPath, profile.dbFileName).absolutePath
                    val opened = DunBlurEngine.open(dbPath)
                    engine = opened
                    opened.getDeskSnapshot(today)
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

    fun refresh() {
        mutate(toast = null) { /* re-fetch snapshot */ }
    }

    fun captureRaw(text: String) {
        if (text.isBlank()) return
        mutate(toast = "Saved to vault") { eng ->
            eng.captureRaw(text)
        }
    }

    fun seedSampleDay() {
        mutate(toast = "Loaded sample day") { eng ->
            eng.seedSampleDay(today)
        }
    }

    fun setDayMode(mode: FfiDayMode) {
        mutate(toast = null) { eng ->
            eng.setDayMode(today, mode)
        }
    }

    fun setEnergy(energy: FfiEnergyLevel) {
        mutate(toast = null) { eng ->
            eng.setEnergy(today, energy)
        }
    }

    fun acceptBlock(blockId: Long) {
        mutate(toast = "Block accepted") { eng ->
            eng.acceptFluidBlock(blockId)
        }
    }

    fun vetoBlock(blockId: Long) {
        mutate(toast = "Block vetoed") { eng ->
            eng.vetoFluidBlock(today, blockId)
        }
    }

    fun startDay() {
        mutate(toast = "Day started") { eng ->
            eng.completeBriefing(today)
        }
        _state.value = _state.value.copy(showBriefing = false)
    }

    fun openBriefing() {
        _state.value = _state.value.copy(showBriefing = true)
    }

    fun closeBriefing() {
        _state.value = _state.value.copy(showBriefing = false)
    }

    fun enterFocus(item: FfiItem) {
        _state.value = _state.value.copy(focusedItem = item)
    }

    fun exitFocusWithBreadcrumb(itemId: Long, sentence: String, markDone: Boolean) {
        _state.value = _state.value.copy(focusedItem = null)
        mutate(toast = if (markDone) "Completed & saved breadcrumb" else "Breadcrumb saved") { eng ->
            if (sentence.isNotBlank()) {
                eng.saveBreadcrumb(itemId, sentence)
            }
            if (markDone) {
                eng.completeItem(itemId)
            }
        }
    }

    fun addQuickItem(
        title: String,
        bucket: FfiBucket,
        lens: FfiDomainLens,
        energy: FfiEnergyLevel,
        importance: Int,
        estMinutes: Int,
        cue: String?,
    ) {
        if (title.isBlank()) return
        val workspaceRef = if (lens == FfiDomainLens.MAKER) cue?.takeIf { it.isNotBlank() } else null
        val waitingOn = if (lens == FfiDomainLens.MANAGER) cue?.takeIf { it.isNotBlank() } else null
        val riskiestBet = if (lens == FfiDomainLens.BET) cue?.takeIf { it.isNotBlank() } else null
        mutate(toast = "Added to vault") { eng ->
            eng.addQuickItem(
                title = title,
                bucket = bucket,
                domainLens = lens,
                energyReq = energy,
                importance = importance,
                estMinutes = estMinutes,
                workspaceRef = workspaceRef,
                waitingOn = waitingOn,
                riskiestBet = riskiestBet,
            )
        }
    }

    fun triageDump(
        dumpId: Long,
        state: FfiTriageState,
        bucket: FfiBucket? = null,
        lens: FfiDomainLens? = null,
    ) {
        mutate(toast = if (state == FfiTriageState.ACTION) "Promoted to active item" else "Filed in vault") { eng ->
            eng.triageRawDump(dumpId, state, bucket, lens)
        }
    }

    fun clearToast() {
        _state.value = _state.value.copy(toastMessage = null)
    }

    private fun mutate(toast: String?, block: (DunBlurEngine) -> Unit) {
        val currentEngine = engine ?: return
        viewModelScope.launch {
            try {
                val snap = withContext(Dispatchers.IO) {
                    block(currentEngine)
                    currentEngine.getDeskSnapshot(today)
                }
                _state.value = _state.value.copy(
                    snapshot = snap,
                    toastMessage = toast,
                    errorMessage = null,
                )
            } catch (e: Exception) {
                _state.value = _state.value.copy(
                    errorMessage = e.message ?: "Action failed",
                )
            }
        }
    }

    override fun onCleared() {
        super.onCleared()
        engine?.close()
    }
}
