package com.dunblur.app.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.rounded.Menu
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.dunblur.app.Bucket
import com.dunblur.app.DayMode
import com.dunblur.app.DeskController
import com.dunblur.app.DeskSnapshotModel
import com.dunblur.app.DomainLens
import com.dunblur.app.EnergyLevel
import com.dunblur.app.ItemModel
import com.dunblur.app.RawDumpModel
import com.dunblur.app.ThemePreference
import com.dunblur.app.TimelineBlockModel
import com.dunblur.app.TimelineKind
import com.dunblur.app.TriageState
import com.dunblur.app.VaultProfile
import kotlinx.coroutines.delay

private enum class Screen(val label: String) {
    DESK("Desk"),
    TIMELINE("Timeline"),
    VAULT("Vault"),
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DunBlurApp(
    controller: DeskController,
    onSystemBarStyleChange: (Boolean) -> Unit = {},
) {
    val ui by controller.state.collectAsState()
    var currentScreen by remember { mutableStateOf(Screen.DESK) }
    var showDrawer by remember { mutableStateOf(false) }
    var showQuickCapture by remember { mutableStateOf(false) }
    var showDecisionSheet by remember { mutableStateOf(false) }
    var showAddItemDialog by remember { mutableStateOf(false) }
    var showDecayReviewSheet by remember { mutableStateOf(false) }
    var showRecycleBinSheet by remember { mutableStateOf(false) }
    var showTomlDialog by remember { mutableStateOf(false) }
    var intakeScope by remember { mutableStateOf<Pair<Long?, String?>?>(null) }
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(ui.toast) {
        val toast = ui.toast ?: return@LaunchedEffect
        val result = snackbarHostState.showSnackbar(
            message = toast.message,
            actionLabel = toast.undoLabel,
            duration = if (toast.undoLabel != null) SnackbarDuration.Long else SnackbarDuration.Short,
        )
        if (result == SnackbarResult.ActionPerformed) {
            toast.onUndo?.invoke()
        }
        controller.clearToast()
    }

    DunBlurTheme(
        profile = ui.profile,
        themePreference = ui.themePreference,
        onDarkThemeResolved = onSystemBarStyleChange,
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background),
            contentAlignment = Alignment.TopCenter,
        ) {
            Box(
                modifier = Modifier
                    .widthIn(max = 460.dp)
                    .fillMaxSize(),
            ) {
                val focused = ui.focusedItem
                val activeCard = ui.activeNodeCard
                val allLiveItems = remember(ui.snapshot) {
                    ui.snapshot?.let { it.topThree + it.vaultItems }.orEmpty()
                }
                if (focused != null) {
                    FocusModeScreen(
                        item = focused,
                        onQuickCapture = { showQuickCapture = true },
                        onKillBet = { id, reason -> controller.killBet(id, reason) },
                        onExitWithBreadcrumb = { sentence, markDone ->
                            controller.exitFocusWithBreadcrumb(focused.id, sentence, markDone)
                        },
                    )
                } else if (activeCard != null) {
                    NodeCardScreen(
                        cardState = activeCard,
                        allItems = allLiveItems,
                        canGoBack = ui.canGoBack,
                        canGoForward = ui.canGoForward,
                        onGoBack = { controller.navigateBack() },
                        onGoForward = { controller.navigateForward() },
                        onClose = { controller.closeNodeCard() },
                        onNavigateToNode = { controller.openNodeCard(it) },
                        onSaveTitleAndNote = { id, title, note ->
                            controller.saveNodeTitleAndNote(id, title, note)
                        },
                        onReparent = { id, parentId -> controller.reparentNode(id, parentId) },
                        onUpdateAliases = { id, aliases -> controller.updateNodeAliases(id, aliases) },
                        onTogglePinToDesk = { controller.togglePinToDesk(it) },
                        onResolveRetention = { id, choice -> controller.resolveRetention(id, choice) },
                        onKillBet = { id, reason -> controller.killBet(id, reason) },
                        onStartFocus = { controller.enterFocus(it) },
                    )
                } else {
                    Scaffold(
                        containerColor = MaterialTheme.colorScheme.background,
                        snackbarHost = { SnackbarHost(snackbarHostState) },
                        topBar = {
                            TopAppBar(
                                colors = TopAppBarDefaults.topAppBarColors(
                                    containerColor = MaterialTheme.colorScheme.background,
                                ),
                                navigationIcon = {
                                    if (currentScreen != Screen.DESK) {
                                        IconButton(onClick = { currentScreen = Screen.DESK }) {
                                            Icon(
                                                imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                                                contentDescription = "Back to Desk",
                                                tint = MaterialTheme.colorScheme.onSurface,
                                            )
                                        }
                                    }
                                },
                                title = {
                                    Text(
                                        text = when (currentScreen) {
                                            Screen.DESK -> "dun-blur"
                                            Screen.TIMELINE -> "Timeline"
                                            Screen.VAULT -> "Vault"
                                        },
                                        style = MaterialTheme.typography.titleMedium,
                                        fontWeight = FontWeight.Medium,
                                        color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.85f),
                                    )
                                },
                                actions = {
                                    IconButton(onClick = { showDrawer = true }) {
                                        Icon(
                                            imageVector = Icons.Rounded.Menu,
                                            contentDescription = "Menu",
                                            tint = MaterialTheme.colorScheme.onSurface,
                                        )
                                    }
                                },
                            )
                        },
                    ) { innerPadding ->
                        Box(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(innerPadding),
                        ) {
                            val snapshot = ui.snapshot
                            when {
                                ui.loading -> {
                                    CircularProgressIndicator(modifier = Modifier.align(Alignment.Center))
                                }
                                ui.errorMessage != null -> {
                                    Column(
                                        modifier = Modifier
                                            .align(Alignment.Center)
                                            .padding(24.dp),
                                        horizontalAlignment = Alignment.CenterHorizontally,
                                    ) {
                                        Text(
                                            text = ui.errorMessage ?: "Error",
                                            style = MaterialTheme.typography.bodyMedium,
                                        )
                                        Spacer(Modifier.height(12.dp))
                                        Button(onClick = { controller.refresh() }) {
                                            Text("Retry")
                                        }
                                    }
                                }
                                snapshot != null -> {
                                    when (currentScreen) {
                                        Screen.DESK -> DeskGridScreen(
                                            snapshot = snapshot,
                                            onFocusItem = { controller.openNodeCard(it.id) },
                                            onOpenVault = { currentScreen = Screen.VAULT },
                                            onEmptySlotTap = { intakeScope = null to null },
                                        )
                                        Screen.TIMELINE -> TimelineScreen(
                                            snapshot = snapshot,
                                            onAcceptBlock = { controller.acceptBlock(it) },
                                            onVetoBlock = { controller.vetoBlock(it) },
                                            onOpenBriefing = { controller.openBriefing() },
                                        )
                                        Screen.VAULT -> VaultScreen(
                                            snapshot = snapshot,
                                            onFocusItem = { controller.openNodeCard(it.id) },
                                            onOpenAddItem = { showAddItemDialog = true },
                                            onSeedSample = { controller.seedSampleDay() },
                                            onOpenDecisions = { showDecisionSheet = true },
                                        )
                                    }
                                }
                            }
                        }
                    }

                    // Full-height right-hand slide-out drawer (#23) with Project Map (#24) & Fuzzy Search (#25)
                    val snap = ui.snapshot
                    if (snap != null) {
                        RightSlideOutDrawer(
                            visible = showDrawer,
                            currentScreen = currentScreen,
                            currentProfile = ui.profile,
                            currentTheme = ui.themePreference,
                            snapshot = snap,
                            onSelectScreen = { screen ->
                                currentScreen = screen
                                showDrawer = false
                            },
                            onOpenItem = { item ->
                                showDrawer = false
                                controller.openNodeCard(item.id)
                            },
                            onLaunchIntake = { parentId, parentTitle ->
                                showDrawer = false
                                intakeScope = parentId to parentTitle
                            },
                            onOpenDecayReview = {
                                showDrawer = false
                                showDecayReviewSheet = true
                            },
                            onOpenRecycleBin = {
                                showDrawer = false
                                showRecycleBinSheet = true
                            },
                            onOpenTomlExport = {
                                showDrawer = false
                                showTomlDialog = true
                            },
                            onQuickCapture = { text ->
                                controller.captureRaw(text)
                                showDrawer = false
                            },
                            onOpenBriefing = {
                                showDrawer = false
                                controller.openBriefing()
                            },
                            onSelectProfile = { profile ->
                                controller.switchProfile(profile)
                            },
                            onSelectTheme = { pref ->
                                controller.setThemePreference(pref)
                            },
                            onOpenDecisions = {
                                showDrawer = false
                                showDecisionSheet = true
                            },
                            onSeedSample = {
                                showDrawer = false
                                controller.seedSampleDay()
                            },
                            onDismiss = { showDrawer = false },
                        )
                    }

                    if (ui.showBriefing && ui.snapshot != null) {
                        MorningBriefingDialog(
                            snapshot = ui.snapshot!!,
                            onSelectDayMode = { controller.setDayMode(it) },
                            onSelectEnergy = { controller.setEnergy(it) },
                            onAcceptBlock = { controller.acceptBlock(it) },
                            onVetoBlock = { controller.vetoBlock(it) },
                            onStartDay = { controller.startDay() },
                            onDismiss = { controller.closeBriefing() },
                        )
                    }

                    if (showDecisionSheet && ui.snapshot != null) {
                        DecisionNeededSheet(
                            dumps = ui.snapshot!!.pendingDecisions,
                            onTriage = { dumpId, state, bucket, lens ->
                                controller.triageDump(dumpId, state, bucket, lens)
                            },
                            onDismiss = { showDecisionSheet = false },
                        )
                    }

                    if (showAddItemDialog) {
                        AddItemDialog(
                            defaultBucket = if (ui.profile == VaultProfile.WORK) Bucket.WORK else Bucket.FAMILY,
                            onAdd = { title, bucket, lens, energy, imp, mins, cue ->
                                controller.addQuickItem(title, bucket, lens, energy, imp, mins, cue)
                                showAddItemDialog = false
                            },
                            onDismiss = { showAddItemDialog = false },
                        )
                    }

                    val activeIntake = intakeScope
                    if (activeIntake != null && ui.snapshot != null) {
                        val suggestions = ui.snapshot!!.pendingDecisions.map { it.content } +
                            ui.snapshot!!.vaultItems.take(3).map { it.title }
                        IntakeNodeSheet(
                            scopedParentTitle = activeIntake.second,
                            scopedParentId = activeIntake.first,
                            suggestions = suggestions.distinct().take(3),
                            onSubmitIntake = { text, parentId, answers ->
                                controller.submitIntake(text, parentId, answers)
                            },
                            onAutoCreated = {
                                intakeScope = null
                                showDrawer = true
                            },
                            onDismiss = { intakeScope = null },
                        )
                    }

                    if (showDecayReviewSheet && ui.snapshot != null) {
                        DecayReviewSheet(
                            prompts = ui.snapshot!!.dueDecayReviews,
                            onResolveUnreviewed = { id, keep -> controller.resolveUnreviewed(id, keep) },
                            onResolveRetention = { id, choice -> controller.resolveRetention(id, choice) },
                            onDismiss = { showDecayReviewSheet = false },
                        )
                    }

                    if (showRecycleBinSheet) {
                        RecycleBinSheet(
                            entries = ui.recycleBin,
                            onRestore = { controller.restoreFromRecycleBin(it) },
                            onEmptyNow = { controller.emptyRecycleBin() },
                            onDismiss = { showRecycleBinSheet = false },
                        )
                    }

                    if (showTomlDialog) {
                        TomlMindmapDialog(
                            vaultLabel = ui.profile.label,
                            onLoadToml = { controller.exportMindmapToml() },
                            onImportToml = { raw ->
                                controller.importMindmapToml(raw)
                                showTomlDialog = false
                            },
                            onDismiss = { showTomlDialog = false },
                        )
                    }
                }

                if (showQuickCapture) {
                    QuickCaptureSheet(
                        onSubmit = { text ->
                            controller.captureRaw(text)
                            showQuickCapture = false
                        },
                        onDismiss = { showQuickCapture = false },
                    )
                }
            }
        }
    }
}

/**
 * Right-Hand Full-Height Slide-Out Drawer (#23):
 * 1. Full-width pinned top Collapse Bar (`Hide menu »`)
 * 2. Project Map + Fuzzy Search (primary section occupying main drawer area)
 * 3. Compact Secondary Actions (Quick Capture + Timeline · Vault)
 * 4. Quiet Collapsed Settings Footer (Work / Home, Gruvbox Light / Dark, Morning Briefing)
 */
@Composable
private fun RightSlideOutDrawer(
    visible: Boolean,
    currentScreen: Screen,
    currentProfile: VaultProfile,
    currentTheme: ThemePreference,
    snapshot: DeskSnapshotModel,
    onSelectScreen: (Screen) -> Unit,
    onOpenItem: (ItemModel) -> Unit,
    onLaunchIntake: (Long?, String?) -> Unit,
    onOpenDecayReview: () -> Unit,
    onOpenRecycleBin: () -> Unit,
    onOpenTomlExport: () -> Unit,
    onQuickCapture: (String) -> Unit,
    onOpenBriefing: () -> Unit,
    onSelectProfile: (VaultProfile) -> Unit,
    onSelectTheme: (ThemePreference) -> Unit,
    onOpenDecisions: () -> Unit,
    onSeedSample: () -> Unit,
    onDismiss: () -> Unit,
) {
    var captureText by remember { mutableStateOf("") }
    var settingsExpanded by remember { mutableStateOf(false) }

    Box(modifier = Modifier.fillMaxSize()) {
        // Dimmed backdrop behind Desk
        AnimatedVisibility(
            visible = visible,
            enter = fadeIn(),
            exit = fadeOut(),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(Color.Black.copy(alpha = 0.38f))
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onDismiss,
                    ),
            )
        }

        // Right-aligned ~90% width full-height drawer
        AnimatedVisibility(
            visible = visible,
            enter = slideInHorizontally(initialOffsetX = { it }),
            exit = slideOutHorizontally(targetOffsetX = { it }),
            modifier = Modifier.align(Alignment.CenterEnd),
        ) {
            Surface(
                color = MaterialTheme.colorScheme.background,
                shadowElevation = 12.dp,
                shape = RoundedCornerShape(topStart = 20.dp, bottomStart = 20.dp),
                modifier = Modifier
                    .fillMaxHeight()
                    .fillMaxWidth(0.90f),
            ) {
                BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
                    val mapHeight = (maxHeight - 250.dp).coerceAtLeast(240.dp)
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .statusBarsPadding()
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = 16.dp, vertical = 10.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        // 1. Pinned Top Collapse Bar
                        Surface(
                            shape = RoundedCornerShape(10.dp),
                            color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.7f),
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .clickable(onClick = onDismiss),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 14.dp, vertical = 10.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "Project Map",
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.SemiBold,
                                    color = MaterialTheme.colorScheme.onSurface,
                                )
                                Text(
                                    text = "Close",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.primary,
                                )
                            }
                        }

                        // 2. Project Map (primary viewport area of drawer, never crushed when Settings opens)
                        ProjectMapSection(
                            profile = currentProfile,
                            snapshot = snapshot,
                            onOpenItem = onOpenItem,
                            onLaunchIntake = onLaunchIntake,
                            onOpenDecayReview = onOpenDecayReview,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(mapHeight),
                        )

                        // 3. Compact Secondary Actions
                        OutlinedTextField(
                            value = captureText,
                            onValueChange = { captureText = it },
                            placeholder = { Text("Quick capture to vault...") },
                            singleLine = true,
                            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                            keyboardActions = KeyboardActions(
                                onDone = {
                                    if (captureText.isNotBlank()) {
                                        onQuickCapture(captureText)
                                        captureText = ""
                                    }
                                },
                            ),
                            trailingIcon = {
                                if (captureText.isNotBlank()) {
                                    TextButton(
                                        onClick = {
                                            onQuickCapture(captureText)
                                            captureText = ""
                                        },
                                    ) {
                                        Text("Save")
                                    }
                                }
                            },
                            modifier = Modifier.fillMaxWidth(),
                        )

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            if (currentScreen != Screen.DESK) {
                                OutlinedButton(
                                    onClick = { onSelectScreen(Screen.DESK) },
                                    modifier = Modifier
                                        .weight(1f)
                                        .heightIn(min = 44.dp),
                                ) {
                                    Text("Desk")
                                }
                            }
                            OutlinedButton(
                                onClick = { onSelectScreen(Screen.TIMELINE) },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 44.dp),
                            ) {
                                Text("Timeline")
                            }
                            OutlinedButton(
                                onClick = { onSelectScreen(Screen.VAULT) },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 44.dp),
                            ) {
                                Text("Vault")
                            }
                        }

                        if (snapshot.pendingDecisions.isNotEmpty()) {
                            Button(
                                onClick = onOpenDecisions,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = 44.dp),
                            ) {
                                Text("Review ${snapshot.pendingDecisions.size} Quick Notes")
                            }
                        }

                        Spacer(Modifier.height(4.dp))

                        // 4. Quiet Collapsed Settings Footer
                        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = 44.dp)
                                    .clip(RoundedCornerShape(8.dp))
                                    .clickable { settingsExpanded = !settingsExpanded }
                                    .padding(vertical = 8.dp, horizontal = 6.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "Settings",
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Text(
                                    text = if (settingsExpanded) "Hide" else "${currentProfile.label} · ${currentTheme.label}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.8f),
                                )
                            }

                        if (settingsExpanded) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "Space",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    VaultProfile.entries.forEach { profile ->
                                        FilterChip(
                                            selected = currentProfile == profile,
                                            onClick = { onSelectProfile(profile) },
                                            label = { Text(profile.label) },
                                        )
                                    }
                                }
                            }

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "Theme",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    ThemePreference.entries.forEach { pref ->
                                        FilterChip(
                                            selected = currentTheme == pref,
                                            onClick = { onSelectTheme(pref) },
                                            label = {
                                                Text(
                                                    if (pref == ThemePreference.GRUVBOX_LIGHT) "Light" else "Dark",
                                                )
                                            },
                                        )
                                    }
                                }
                            }

                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                OutlinedButton(
                                    onClick = onOpenBriefing,
                                    modifier = Modifier.weight(1f),
                                ) {
                                    Text("Morning Check-In")
                                }
                                OutlinedButton(
                                    onClick = onOpenRecycleBin,
                                    modifier = Modifier.weight(1f),
                                ) {
                                    Text(
                                        if (snapshot.recycleBinCount > 0) {
                                            "Recycle Bin (${snapshot.recycleBinCount})"
                                        } else {
                                            "Recycle Bin"
                                        },
                                    )
                                }
                            }

                            OutlinedButton(
                                onClick = onOpenTomlExport,
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text("Mindmap TOML (Export / Import)")
                            }

                            if (snapshot.topThree.isEmpty() && snapshot.vaultItems.isEmpty()) {
                                OutlinedButton(
                                    onClick = onSeedSample,
                                    modifier = Modifier.fillMaxWidth(),
                                ) {
                                    Text("Load Sample Day")
                                }
                            }
                        }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun DeskGridScreen(
    snapshot: DeskSnapshotModel,
    onFocusItem: (ItemModel) -> Unit,
    onOpenVault: () -> Unit,
    onEmptySlotTap: () -> Unit,
) {
    val active = snapshot.topThree.take(3)
    val slot1 = active.getOrNull(0)
    val slot2 = active.getOrNull(1)
    val slot3 = active.getOrNull(2)

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp, vertical = 12.dp),
        contentAlignment = Alignment.Center,
    ) {
        val tileSize = minOf((maxWidth - 12.dp) / 2f, (maxHeight - 12.dp) / 2f).coerceAtLeast(132.dp)
        Column(
            modifier = Modifier.verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                DeskSlot(
                    item = slot1,
                    onFocus = onFocusItem,
                    onEmptyTap = onEmptySlotTap,
                    modifier = Modifier.size(tileSize),
                )
                DeskSlot(
                    item = slot2,
                    onFocus = onFocusItem,
                    onEmptyTap = onEmptySlotTap,
                    modifier = Modifier.size(tileSize),
                )
            }
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                DeskSlot(
                    item = slot3,
                    onFocus = onFocusItem,
                    onEmptyTap = onEmptySlotTap,
                    modifier = Modifier.size(tileSize),
                )
                VaultSquareTile(
                    vaultItems = snapshot.vaultItems,
                    vaultCount = snapshot.vaultCount,
                    totalRawDumps = snapshot.totalRawDumps,
                    onClick = onOpenVault,
                    modifier = Modifier.size(tileSize),
                )
            }
        }
    }
}

@Composable
private fun DeskSlot(
    item: ItemModel?,
    onFocus: (ItemModel) -> Unit,
    onEmptyTap: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (item != null) {
        ActiveFocusSquare(
            item = item,
            onClick = { onFocus(item) },
            modifier = modifier,
        )
    } else {
        EmptySquarePlaceholder(
            onClick = onEmptyTap,
            modifier = modifier,
        )
    }
}

@Composable
private fun ActiveFocusSquare(
    item: ItemModel,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val contrastAlpha = item.freshness.coerceIn(0.50f, 1.0f)
    Card(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surface,
        ),
        modifier = modifier.alpha(contrastAlpha),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = "${humanLensLabel(item.domainLens)} · ${item.estMinutes} min",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )

            Text(
                text = item.title,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurface,
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
            )

            Spacer(Modifier.weight(1f))

            val breadcrumb = item.breadcrumb?.takeIf { it.isNotBlank() }
            if (breadcrumb != null) {
                Text(
                    text = "\"$breadcrumb\"",
                    style = MaterialTheme.typography.bodySmall,
                    fontStyle = FontStyle.Italic,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun EmptySquarePlaceholder(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val outlineColor = MaterialTheme.colorScheme.outline.copy(alpha = 0.35f)
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(16.dp))
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(modifier = Modifier.matchParentSize()) {
            drawRoundRect(
                color = outlineColor,
                cornerRadius = CornerRadius(16.dp.toPx(), 16.dp.toPx()),
                style = Stroke(
                    width = 1.dp.toPx(),
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(12f, 10f), 0f),
                ),
            )
        }
        Text(
            text = "+ Open slot",
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.55f),
        )
    }
}

@Composable
private fun VaultSquareTile(
    vaultItems: List<ItemModel>,
    vaultCount: Int,
    totalRawDumps: Int,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val outlineColor = MaterialTheme.colorScheme.outline.copy(alpha = 0.55f)
    val preview = vaultItems.take(3)
    val totalInVault = vaultCount + totalRawDumps

    Box(
        modifier = modifier
            .clip(RoundedCornerShape(16.dp))
            .clickable(onClick = onClick),
    ) {
        Surface(
            shape = RoundedCornerShape(16.dp),
            color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f),
            modifier = Modifier.fillMaxSize(),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(14.dp),
                verticalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    if (preview.isEmpty()) {
                        Text(
                            text = "Quiet vault",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.55f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    } else {
                        preview.forEach { item ->
                            Text(
                                text = "· ${item.title}",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }

                Text(
                    text = if (totalInVault > 0) "+$totalInVault in vault" else "Open vault",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.65f),
                    modifier = Modifier.align(Alignment.End),
                )
            }
        }

        Canvas(modifier = Modifier.matchParentSize()) {
            drawRoundRect(
                color = outlineColor,
                cornerRadius = CornerRadius(16.dp.toPx(), 16.dp.toPx()),
                style = Stroke(
                    width = 1.dp.toPx(),
                    pathEffect = PathEffect.dashPathEffect(floatArrayOf(12f, 10f), 0f),
                ),
            )
        }
    }
}

@Composable
private fun TimelineBlockCard(
    block: TimelineBlockModel,
    onAccept: (Long) -> Unit,
    onVeto: (Long) -> Unit,
) {
    val isDraft = block.kind == TimelineKind.FLUID_DRAFT
    val outlineColor = MaterialTheme.colorScheme.primary
    val containerColor = when (block.kind) {
        TimelineKind.HARD_ANCHOR -> MaterialTheme.colorScheme.surfaceVariant
        TimelineKind.FLUID_ACCEPTED -> MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.65f)
        TimelineKind.FLUID_DRAFT -> MaterialTheme.colorScheme.surface
    }

    Box(
        modifier = Modifier
            .fillMaxWidth()
            .alpha(if (isDraft) 0.85f else 1.0f),
    ) {
        Surface(
            shape = RoundedCornerShape(12.dp),
            color = containerColor,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp, vertical = 12.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "${formatTimeRange(block.startAt, block.endAt)} · ${
                            when (block.kind) {
                                TimelineKind.HARD_ANCHOR -> "Scheduled"
                                TimelineKind.FLUID_ACCEPTED -> "Planned"
                                TimelineKind.FLUID_DRAFT -> "Suggested"
                            }
                        }",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = block.title,
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = FontWeight.Medium,
                    )
                }

                if (isDraft && block.fluidBlockId != null) {
                    Row {
                        IconButton(onClick = { onAccept(block.fluidBlockId) }) {
                            Icon(
                                Icons.Default.Check,
                                contentDescription = "Accept",
                                tint = MaterialTheme.colorScheme.primary,
                            )
                        }
                        IconButton(onClick = { onVeto(block.fluidBlockId) }) {
                            Icon(
                                Icons.Default.Close,
                                contentDescription = "Dismiss",
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
            }
        }

        if (isDraft) {
            Canvas(modifier = Modifier.matchParentSize()) {
                drawRoundRect(
                    color = outlineColor.copy(alpha = 0.65f),
                    cornerRadius = CornerRadius(12.dp.toPx(), 12.dp.toPx()),
                    style = Stroke(
                        width = 1.5.dp.toPx(),
                        pathEffect = PathEffect.dashPathEffect(floatArrayOf(14f, 10f), 0f),
                    ),
                )
            }
        }
    }
}

@Composable
private fun TimelineScreen(
    snapshot: DeskSnapshotModel,
    onAcceptBlock: (Long) -> Unit,
    onVetoBlock: (Long) -> Unit,
    onOpenBriefing: () -> Unit,
) {
    LazyColumn(
        contentPadding = PaddingValues(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
        modifier = Modifier.fillMaxSize(),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "${dayModeLabel(snapshot.dayMode)} · ${energyLabel(snapshot.energyLevel)} Energy",
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.primary,
                )
                TextButton(onClick = onOpenBriefing) {
                    Text("Adjust Day")
                }
            }
        }
        if (snapshot.timeline.isEmpty()) {
            item {
                Text(
                    text = "No events or suggested blocks yet.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        } else {
            items(snapshot.timeline, key = { it.id }) { block ->
                TimelineBlockCard(
                    block = block,
                    onAccept = onAcceptBlock,
                    onVeto = onVetoBlock,
                )
            }
        }
    }
}

@Composable
private fun VaultScreen(
    snapshot: DeskSnapshotModel,
    onFocusItem: (ItemModel) -> Unit,
    onOpenAddItem: () -> Unit,
    onSeedSample: () -> Unit,
    onOpenDecisions: () -> Unit,
) {
    var query by remember { mutableStateOf("") }
    val filteredVault = remember(snapshot.vaultItems, query) {
        if (query.isBlank()) {
            snapshot.vaultItems
        } else {
            snapshot.vaultItems.filter { it.title.contains(query, ignoreCase = true) }
        }
    }

    LazyColumn(
        contentPadding = PaddingValues(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
        modifier = Modifier.fillMaxSize(),
    ) {
        item {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                placeholder = { Text("Search vault...") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
        }
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "${snapshot.totalRawDumps} quick notes · ${snapshot.vaultCount} parked or waiting",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                OutlinedButton(onClick = onOpenAddItem) {
                    Text("+ Item")
                }
            }
        }
        if (snapshot.pendingDecisions.isNotEmpty()) {
            item {
                Button(onClick = onOpenDecisions, modifier = Modifier.fillMaxWidth()) {
                    Text("Review ${snapshot.pendingDecisions.size} Quick Notes")
                }
            }
        }
        if (filteredVault.isEmpty() && snapshot.topThree.isEmpty()) {
            item {
                OutlinedButton(onClick = onSeedSample, modifier = Modifier.fillMaxWidth()) {
                    Text("Load sample day")
                }
            }
        } else {
            items(filteredVault, key = { it.id }) { item ->
                VaultItemRow(item = item, onClick = { onFocusItem(item) })
            }
        }
    }
}

@Composable
private fun VaultItemRow(item: ItemModel, onClick: () -> Unit) {
    Surface(
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surface,
        modifier = Modifier
            .fillMaxWidth()
            .alpha(item.freshness.coerceIn(0.50f, 0.92f))
            .clickable(onClick = onClick),
    ) {
        Column(modifier = Modifier.padding(14.dp)) {
            Text(
                text = "${humanLensLabel(item.domainLens)} · ${item.estMinutes} min",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(Modifier.height(4.dp))
            Text(
                text = item.title,
                style = MaterialTheme.typography.bodyMedium,
                fontWeight = FontWeight.Medium,
            )
            item.waitingOn?.takeIf { it.isNotBlank() }?.let {
                Spacer(Modifier.height(2.dp))
                Text(
                    text = "Waiting on: $it",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
        }
    }
}

@Composable
private fun FocusModeScreen(
    item: ItemModel,
    onQuickCapture: () -> Unit,
    onKillBet: (Long, String) -> Unit,
    onExitWithBreadcrumb: (String, Boolean) -> Unit,
) {
    var elapsedSeconds by remember(item.id) { mutableLongStateOf(0L) }
    var showExitGate by remember { mutableStateOf(false) }
    var exitAsDone by remember { mutableStateOf(false) }
    var showKillBetDialog by remember { mutableStateOf(false) }

    LaunchedEffect(item.id) {
        while (true) {
            delay(1000)
            elapsedSeconds += 1
        }
    }

    val mins = (elapsedSeconds / 60).toString().padStart(2, '0')
    val secs = (elapsedSeconds % 60).toString().padStart(2, '0')

    Scaffold(containerColor = MaterialTheme.colorScheme.background) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(24.dp),
            verticalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconButton(
                        onClick = {
                            exitAsDone = false
                            showExitGate = true
                        },
                    ) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                            contentDescription = "Back to Desk",
                            tint = MaterialTheme.colorScheme.onSurface,
                        )
                    }
                    Text(
                        text = humanLensLabel(item.domainLens),
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
                Text(
                    text = "$mins:$secs",
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }

            Column {
                Text(
                    text = item.title,
                    style = MaterialTheme.typography.headlineMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                Spacer(Modifier.height(14.dp))
                item.workspaceRef?.takeIf { it.isNotBlank() }?.let {
                    Text(
                        text = "Project: $it",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(Modifier.height(6.dp))
                }
                item.waitingOn?.takeIf { it.isNotBlank() }?.let {
                    Text(
                        text = "Waiting on: $it",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(Modifier.height(6.dp))
                }
                item.riskiestBet?.takeIf { it.isNotBlank() }?.let {
                    Text(
                        text = "Key question: $it",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(Modifier.height(6.dp))
                }
                item.breadcrumb?.takeIf { it.isNotBlank() }?.let {
                    Text(
                        text = "Where you left off: \"$it\"",
                        style = MaterialTheme.typography.bodyMedium,
                        fontStyle = FontStyle.Italic,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (item.domainLens == DomainLens.BET) {
                    TextButton(
                        onClick = { showKillBetDialog = true },
                        modifier = Modifier.align(Alignment.End),
                    ) {
                        Text("Close experiment…")
                    }
                }
                OutlinedButton(
                    onClick = onQuickCapture,
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 48.dp),
                ) {
                    Text("Jot down a stray thought")
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    OutlinedButton(
                        onClick = {
                            exitAsDone = false
                            showExitGate = true
                        },
                        modifier = Modifier
                            .weight(1f)
                            .heightIn(min = 52.dp),
                    ) {
                        Text("Pause")
                    }
                    Button(
                        onClick = {
                            exitAsDone = true
                            showExitGate = true
                        },
                        modifier = Modifier
                            .weight(1f)
                            .heightIn(min = 52.dp),
                    ) {
                        Text("Done")
                    }
                }
            }
        }
    }

    if (showExitGate) {
        var sentence by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showExitGate = false },
            title = { Text("Leave a Quick Note for Next Time") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    item.workspaceRef?.takeIf { it.isNotBlank() }?.let { repo ->
                        Text(
                            text = "Handoff · $repo",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                    Text(
                        text = "Where is your head at right now? (1 sentence for future you)",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    OutlinedTextField(
                        value = sentence,
                        onValueChange = { sentence = it },
                        placeholder = { Text("Stopped at...") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        showExitGate = false
                        onExitWithBreadcrumb(sentence, exitAsDone)
                    },
                ) {
                    Text(if (exitAsDone) "Save & Finish" else "Save Note")
                }
            },
            dismissButton = {
                TextButton(onClick = { showExitGate = false }) {
                    Text("Stay")
                }
            },
        )
    }

    if (showKillBetDialog) {
        var killReason by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showKillBetDialog = false },
            title = { Text("Close Experiment") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        text = "Why are you closing this experiment? (saved to your log)",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    OutlinedTextField(
                        value = killReason,
                        onValueChange = { killReason = it },
                        placeholder = { Text("What we learned / why stopping...") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        val clean = killReason.trim()
                        if (clean.isNotEmpty()) {
                            showKillBetDialog = false
                            onKillBet(item.id, clean)
                        }
                    },
                    enabled = killReason.isNotBlank(),
                ) {
                    Text("Save & Close")
                }
            },
            dismissButton = {
                TextButton(onClick = { showKillBetDialog = false }) {
                    Text("Cancel")
                }
            },
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun QuickCaptureSheet(
    onSubmit: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var text by remember { mutableStateOf("") }
    val focusRequester = remember { FocusRequester() }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp, vertical = 12.dp),
        ) {
            Text(
                text = "Quick Capture",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                placeholder = { Text("Unload a thought — no folders or tags needed") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(
                    onDone = { if (text.isNotBlank()) onSubmit(text) },
                ),
                modifier = Modifier
                    .fillMaxWidth()
                    .focusRequester(focusRequester),
            )
            Spacer(Modifier.height(12.dp))
            Button(
                onClick = { if (text.isNotBlank()) onSubmit(text) },
                enabled = text.isNotBlank(),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("Save to Vault")
            }
            Spacer(Modifier.height(24.dp))
        }
        LaunchedEffect(Unit) {
            focusRequester.requestFocus()
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MorningBriefingDialog(
    snapshot: DeskSnapshotModel,
    onSelectDayMode: (DayMode) -> Unit,
    onSelectEnergy: (EnergyLevel) -> Unit,
    onAcceptBlock: (Long) -> Unit,
    onVetoBlock: (Long) -> Unit,
    onStartDay: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Morning Check-In") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Kind of day", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    DayMode.entries.forEach { mode ->
                        FilterChip(
                            selected = snapshot.dayMode == mode,
                            onClick = { onSelectDayMode(mode) },
                            label = { Text(dayModeLabel(mode)) },
                        )
                    }
                }

                Text("Energy right now", style = MaterialTheme.typography.labelLarge)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    EnergyLevel.entries.forEach { energy ->
                        FilterChip(
                            selected = snapshot.energyLevel == energy,
                            onClick = { onSelectEnergy(energy) },
                            label = { Text(energyLabel(energy)) },
                        )
                    }
                }

                if (snapshot.timeline.isNotEmpty()) {
                    Text("Suggested blocks", style = MaterialTheme.typography.labelLarge)
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        snapshot.timeline.take(3).forEach { block ->
                            TimelineBlockCard(
                                block = block,
                                onAccept = onAcceptBlock,
                                onVeto = onVetoBlock,
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            Button(onClick = onStartDay) {
                Text("Start Day")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("Later")
            }
        },
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun DecisionNeededSheet(
    dumps: List<RawDumpModel>,
    onTriage: (Long, TriageState, Bucket?, DomainLens?) -> Unit,
    onDismiss: () -> Unit,
) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = "Quick Notes to Sort (${dumps.size})",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
            val top = dumps.firstOrNull()
            if (top == null) {
                Text("All quick notes sorted.")
            } else {
                Card(modifier = Modifier.fillMaxWidth()) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text(top.content, style = MaterialTheme.typography.bodyLarge)
                        Spacer(Modifier.height(12.dp))
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Button(
                                onClick = {
                                    onTriage(top.id, TriageState.ACTION, Bucket.WORK, DomainLens.MAKER)
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 48.dp),
                            ) {
                                Text("Make Active")
                            }
                            OutlinedButton(
                                onClick = {
                                    onTriage(top.id, TriageState.FYI, null, null)
                                },
                                modifier = Modifier
                                    .weight(1f)
                                    .heightIn(min = 48.dp),
                            ) {
                                Text("Keep as Note")
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(20.dp))
        }
    }
}

@Composable
private fun AddItemDialog(
    defaultBucket: Bucket,
    onAdd: (String, Bucket, DomainLens, EnergyLevel, Int, Int, String?) -> Unit,
    onDismiss: () -> Unit,
) {
    var title by remember { mutableStateOf("") }
    var lens by remember { mutableStateOf(DomainLens.MAKER) }
    var energy by remember { mutableStateOf(EnergyLevel.STEADY) }
    var cue by remember { mutableStateOf("") }

    val defaultMinutes = when (lens) {
        DomainLens.MAKER -> 120
        DomainLens.MANAGER -> 30
        DomainLens.BET -> 60
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("New Item") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(
                    value = title,
                    onValueChange = { title = it },
                    label = { Text("What are you working on?") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    DomainLens.entries.forEach { l ->
                        FilterChip(
                            selected = lens == l,
                            onClick = { lens = l },
                            label = { Text(humanLensLabel(l)) },
                        )
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    EnergyLevel.entries.forEach { e ->
                        FilterChip(
                            selected = energy == e,
                            onClick = { energy = e },
                            label = { Text(energyLabel(e)) },
                        )
                    }
                }
                val cueLabel = when (lens) {
                    DomainLens.MAKER -> "Project or repo (optional)"
                    DomainLens.MANAGER -> "Waiting on (optional)"
                    DomainLens.BET -> "Key question to test (optional)"
                }
                OutlinedTextField(
                    value = cue,
                    onValueChange = { cue = it },
                    label = { Text(cueLabel) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        },
        confirmButton = {
            Button(
                onClick = { onAdd(title, defaultBucket, lens, energy, 2, defaultMinutes, cue) },
                enabled = title.isNotBlank(),
            ) {
                Text("Add")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Cancel") }
        },
    )
}

@Composable
private fun TomlMindmapDialog(
    vaultLabel: String,
    onLoadToml: suspend () -> String,
    onImportToml: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var tomlText by remember { mutableStateOf("") }
    var loading by remember { mutableStateOf(true) }

    LaunchedEffect(Unit) {
        tomlText = runCatching { onLoadToml() }.getOrElse { "# Failed to export TOML: ${it.message}" }
        loading = false
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("$vaultLabel Mindmap (TOML)") },
        text = {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = "Copy to back up or edit, or paste TOML below to import.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (loading) {
                    Text(
                        text = "Exporting...",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    OutlinedTextField(
                        value = tomlText,
                        onValueChange = { tomlText = it },
                        minLines = 8,
                        maxLines = 14,
                        textStyle = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        },
        confirmButton = {
            Button(
                onClick = { onImportToml(tomlText) },
                enabled = !loading && tomlText.isNotBlank(),
            ) {
                Text("Import TOML")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Close") }
        },
    )
}

private fun dayModeLabel(mode: DayMode): String = when (mode) {
    DayMode.WORK_DAY -> "Work Day"
    DayMode.FAMILY_DAY -> "Family Day"
    DayMode.HOLIDAY -> "Holiday"
    DayMode.REST_DAY -> "Rest Day"
}

private fun energyLabel(energy: EnergyLevel): String = when (energy) {
    EnergyLevel.DEEP -> "Deep"
    EnergyLevel.STEADY -> "Steady"
    EnergyLevel.LOW -> "Low"
}

private fun formatTimeRange(startIso: String, endIso: String): String {
    val s = startIso.substringAfter('T', startIso).take(5)
    val e = endIso.substringAfter('T', endIso).take(5)
    return "$s–$e"
}
