package com.dunblur.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.CalendarToday
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.Inbox
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.ViewAgenda
import androidx.compose.material.icons.filled.WbSunny
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import com.dunblur.app.DeskViewModel
import com.dunblur.app.VaultProfile
import kotlinx.coroutines.delay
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

private enum class MainTab(val label: String) {
    DESK("Desk"),
    TIMELINE("Timeline"),
    VAULT("Vault"),
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DunBlurApp(viewModel: DeskViewModel) {
    val ui by viewModel.state.collectAsState()
    var currentTab by remember { mutableStateOf(MainTab.DESK) }
    var showQuickCapture by remember { mutableStateOf(false) }
    var showDecisionSheet by remember { mutableStateOf(false) }
    var showAddItemDialog by remember { mutableStateOf(false) }
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(ui.toastMessage) {
        ui.toastMessage?.let { msg ->
            snackbarHostState.showSnackbar(msg)
            viewModel.clearToast()
        }
    }

    DunBlurTheme(profile = ui.profile) {
        val focused = ui.focusedItem
        if (focused != null) {
            FocusModeScreen(
                item = focused,
                onQuickCapture = { showQuickCapture = true },
                onExitWithBreadcrumb = { sentence, markDone ->
                    viewModel.exitFocusWithBreadcrumb(focused.id, sentence, markDone)
                },
            )
        } else {
            Scaffold(
                snackbarHost = { SnackbarHost(snackbarHostState) },
                topBar = {
                    TopAppBar(
                        title = {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                ProfilePill(
                                    current = ui.profile,
                                    onToggle = {
                                        val next = if (ui.profile == VaultProfile.WORK) {
                                            VaultProfile.HOME
                                        } else {
                                            VaultProfile.WORK
                                        }
                                        viewModel.switchProfile(next)
                                    },
                                )
                                Spacer(Modifier.width(12.dp))
                                Text(
                                    text = "dun-blur",
                                    style = MaterialTheme.typography.titleMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        },
                        actions = {
                            val pendingCount = ui.snapshot?.pendingDecisions?.size ?: 0
                            if (pendingCount > 0) {
                                TextButton(onClick = { showDecisionSheet = true }) {
                                    Text("Decide ($pendingCount)")
                                }
                            }
                            IconButton(onClick = { viewModel.openBriefing() }) {
                                Icon(Icons.Default.WbSunny, contentDescription = "Morning Briefing")
                            }
                        },
                    )
                },
                floatingActionButton = {
                    FloatingActionButton(
                        onClick = { showQuickCapture = true },
                        containerColor = MaterialTheme.colorScheme.primary,
                        contentColor = MaterialTheme.colorScheme.onPrimary,
                    ) {
                        Icon(Icons.Default.Add, contentDescription = "Quick Capture")
                    }
                },
                bottomBar = {
                    NavigationBar {
                        NavigationBarItem(
                            selected = currentTab == MainTab.DESK,
                            onClick = { currentTab = MainTab.DESK },
                            icon = { Icon(Icons.Default.ViewAgenda, contentDescription = null) },
                            label = { Text(MainTab.DESK.label) },
                        )
                        NavigationBarItem(
                            selected = currentTab == MainTab.TIMELINE,
                            onClick = { currentTab = MainTab.TIMELINE },
                            icon = { Icon(Icons.Default.CalendarToday, contentDescription = null) },
                            label = { Text(MainTab.TIMELINE.label) },
                        )
                        NavigationBarItem(
                            selected = currentTab == MainTab.VAULT,
                            onClick = { currentTab = MainTab.VAULT },
                            icon = { Icon(Icons.Default.Inbox, contentDescription = null) },
                            label = { Text(MainTab.VAULT.label) },
                        )
                    }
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
                                Button(onClick = { viewModel.refresh() }) {
                                    Text("Retry")
                                }
                            }
                        }
                        snapshot != null -> {
                            when (currentTab) {
                                MainTab.DESK -> ActiveDeskTab(
                                    snapshot = snapshot,
                                    onFocusItem = { viewModel.enterFocus(it) },
                                    onAcceptBlock = { viewModel.acceptBlock(it) },
                                    onVetoBlock = { viewModel.vetoBlock(it) },
                                    onSeedSample = { viewModel.seedSampleDay() },
                                    onOpenBriefing = { viewModel.openBriefing() },
                                    onOpenAddItem = { showAddItemDialog = true },
                                )
                                MainTab.TIMELINE -> TimelineTab(
                                    snapshot = snapshot,
                                    onAcceptBlock = { viewModel.acceptBlock(it) },
                                    onVetoBlock = { viewModel.vetoBlock(it) },
                                    onOpenBriefing = { viewModel.openBriefing() },
                                )
                                MainTab.VAULT -> VaultTab(
                                    snapshot = snapshot,
                                    onFocusItem = { viewModel.enterFocus(it) },
                                    onOpenAddItem = { showAddItemDialog = true },
                                    onOpenDecisions = { showDecisionSheet = true },
                                )
                            }
                        }
                    }
                }
            }

            if (ui.showBriefing && ui.snapshot != null) {
                MorningBriefingDialog(
                    snapshot = ui.snapshot!!,
                    onSelectDayMode = { viewModel.setDayMode(it) },
                    onSelectEnergy = { viewModel.setEnergy(it) },
                    onAcceptBlock = { viewModel.acceptBlock(it) },
                    onVetoBlock = { viewModel.vetoBlock(it) },
                    onStartDay = { viewModel.startDay() },
                    onDismiss = { viewModel.closeBriefing() },
                )
            }

            if (showDecisionSheet && ui.snapshot != null) {
                DecisionNeededSheet(
                    dumps = ui.snapshot!!.pendingDecisions,
                    onTriage = { dumpId, state, bucket, lens ->
                        viewModel.triageDump(dumpId, state, bucket, lens)
                    },
                    onDismiss = { showDecisionSheet = false },
                )
            }

            if (showAddItemDialog) {
                AddItemDialog(
                    defaultBucket = if (ui.profile == VaultProfile.WORK) FfiBucket.WORK else FfiBucket.FAMILY,
                    onAdd = { title, bucket, lens, energy, imp, mins, cue ->
                        viewModel.addQuickItem(title, bucket, lens, energy, imp, mins, cue)
                        showAddItemDialog = false
                    },
                    onDismiss = { showAddItemDialog = false },
                )
            }
        }

        if (showQuickCapture) {
            QuickCaptureSheet(
                onSubmit = { text ->
                    viewModel.captureRaw(text)
                    showQuickCapture = false
                },
                onDismiss = { showQuickCapture = false },
            )
        }
    }
}

@Composable
private fun ProfilePill(current: VaultProfile, onToggle: () -> Unit) {
    Surface(
        shape = RoundedCornerShape(999.dp),
        color = MaterialTheme.colorScheme.primaryContainer,
        modifier = Modifier.clickable(onClick = onToggle),
    ) {
        Text(
            text = current.label,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onPrimaryContainer,
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
        )
    }
}

@Composable
private fun ActiveDeskTab(
    snapshot: FfiDeskSnapshot,
    onFocusItem: (FfiItem) -> Unit,
    onAcceptBlock: (Long) -> Unit,
    onVetoBlock: (Long) -> Unit,
    onSeedSample: () -> Unit,
    onOpenBriefing: () -> Unit,
    onOpenAddItem: () -> Unit,
) {
    var vaultExpanded by remember { mutableStateOf(false) }

    LazyColumn(
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxSize(),
    ) {
        item {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column {
                    Text(
                        text = "${dayModeLabel(snapshot.dayMode)} · ${energyLabel(snapshot.energyLevel)} Energy",
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Text(
                        text = "Top 3 Focus",
                        style = MaterialTheme.typography.headlineSmall,
                        fontWeight = FontWeight.SemiBold,
                    )
                }
                TextButton(onClick = onOpenBriefing) {
                    Text("Briefing")
                }
            }
        }

        if (snapshot.topThree.isEmpty()) {
            item {
                Card(
                    colors = CardDefaults.cardColors(
                        containerColor = MaterialTheme.colorScheme.surfaceVariant,
                    ),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(20.dp)) {
                        Text(
                            text = "Your desk is quiet.",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Medium,
                        )
                        Spacer(Modifier.height(6.dp))
                        Text(
                            text = "Tap + to capture raw thoughts with zero friction, add a structured item, or load a sample day.",
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Spacer(Modifier.height(14.dp))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = onSeedSample) {
                                Text("Load sample day")
                            }
                            OutlinedButton(onClick = onOpenAddItem) {
                                Text("New item")
                            }
                        }
                    }
                }
            }
        } else {
            items(snapshot.topThree, key = { it.id }) { item ->
                FocusCard(item = item, onClick = { onFocusItem(item) })
            }
        }

        if (snapshot.timeline.isNotEmpty()) {
            item {
                Spacer(Modifier.height(4.dp))
                Text(
                    text = "Day Strip",
                    style = MaterialTheme.typography.titleSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            items(snapshot.timeline.take(4), key = { it.id }) { block ->
                TimelineBlockCard(
                    block = block,
                    onAccept = onAcceptBlock,
                    onVeto = onVetoBlock,
                )
            }
        }

        // Collapsed Footer Drawer: Vault & Waiting On (N)
        item {
            Spacer(Modifier.height(4.dp))
            Surface(
                shape = RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.7f),
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { vaultExpanded = !vaultExpanded },
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "Vault & Waiting On (${snapshot.vaultCount}) · Raw sink (${snapshot.totalRawDumps})",
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Icon(
                        imageVector = if (vaultExpanded) Icons.Default.ExpandLess else Icons.Default.ExpandMore,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        }

        if (vaultExpanded) {
            items(snapshot.vaultItems, key = { "vault-${it.id}" }) { item ->
                FocusCard(item = item, onClick = { onFocusItem(item) }, muted = true)
            }
            item {
                OutlinedButton(
                    onClick = onOpenAddItem,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("Add item to vault")
                }
            }
        }

        item { Spacer(Modifier.height(72.dp)) }
    }
}

@Composable
private fun FocusCard(
    item: FfiItem,
    onClick: () -> Unit,
    muted: Boolean = false,
) {
    val contrastAlpha = if (muted) 0.65f else item.freshness.coerceIn(0.4f, 1.0f)
    Card(
        onClick = onClick,
        shape = RoundedCornerShape(14.dp),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surface,
        ),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)),
        modifier = Modifier
            .fillMaxWidth()
            .alpha(contrastAlpha),
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Surface(
                    shape = RoundedCornerShape(6.dp),
                    color = MaterialTheme.colorScheme.secondaryContainer,
                ) {
                    Text(
                        text = "${lensLabel(item.domainLens)} · ${item.estMinutes}m",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                    )
                }
                Icon(
                    imageVector = Icons.Default.PlayArrow,
                    contentDescription = "Focus",
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.size(18.dp),
                )
            }

            Spacer(Modifier.height(8.dp))
            Text(
                text = item.title,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Medium,
            )

            // Lens-specific cue
            val cue = when (item.domainLens) {
                FfiDomainLens.MAKER -> item.workspaceRef?.let { "repo: $it" }
                FfiDomainLens.MANAGER -> item.waitingOn?.let { "waiting on: $it" }
                FfiDomainLens.BET -> item.riskiestBet?.let { "riskiest bet: $it" }
            }
            if (!cue.isNullOrBlank()) {
                Spacer(Modifier.height(4.dp))
                Text(
                    text = cue,
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
            }

            // Single-sentence breadcrumb in muted italic text
            if (!item.breadcrumb.isNullOrBlank()) {
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "\"${item.breadcrumb}\"",
                    style = MaterialTheme.typography.bodySmall,
                    fontStyle = FontStyle.Italic,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun TimelineBlockCard(
    block: FfiTimelineBlock,
    onAccept: (Long) -> Unit,
    onVeto: (Long) -> Unit,
) {
    val isDraft = block.kind == FfiTimelineKind.FLUID_DRAFT
    val outlineColor = MaterialTheme.colorScheme.primary
    val containerColor = when (block.kind) {
        FfiTimelineKind.HARD_ANCHOR -> MaterialTheme.colorScheme.surfaceVariant
        FfiTimelineKind.FLUID_ACCEPTED -> MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.65f)
        FfiTimelineKind.FLUID_DRAFT -> MaterialTheme.colorScheme.surface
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
                                FfiTimelineKind.HARD_ANCHOR -> "ANCHOR"
                                FfiTimelineKind.FLUID_ACCEPTED -> "ACCEPTED"
                                FfiTimelineKind.FLUID_DRAFT -> "PROPOSED"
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
                        IconButton(onClick = { onAccept(block.fluidBlockId!!) }) {
                            Icon(
                                Icons.Default.Check,
                                contentDescription = "Accept",
                                tint = MaterialTheme.colorScheme.primary,
                            )
                        }
                        IconButton(onClick = { onVeto(block.fluidBlockId!!) }) {
                            Icon(
                                Icons.Default.Close,
                                contentDescription = "Veto",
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
private fun TimelineTab(
    snapshot: FfiDeskSnapshot,
    onAcceptBlock: (Long) -> Unit,
    onVetoBlock: (Long) -> Unit,
    onOpenBriefing: () -> Unit,
) {
    LazyColumn(
        contentPadding = PaddingValues(16.dp),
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
                    text = "Today's Timeline",
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.SemiBold,
                )
                TextButton(onClick = onOpenBriefing) {
                    Text("Adjust Mode")
                }
            }
        }
        if (snapshot.timeline.isEmpty()) {
            item {
                Text(
                    text = "No anchors or fluid blocks scheduled yet.",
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
private fun VaultTab(
    snapshot: FfiDeskSnapshot,
    onFocusItem: (FfiItem) -> Unit,
    onOpenAddItem: () -> Unit,
    onOpenDecisions: () -> Unit,
) {
    LazyColumn(
        contentPadding = PaddingValues(16.dp),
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
                    text = "Silent Vault",
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.SemiBold,
                )
                OutlinedButton(onClick = onOpenAddItem) {
                    Text("+ Item")
                }
            }
            Text(
                text = "${snapshot.totalRawDumps} raw captures safely held · ${snapshot.vaultCount} parked / waiting items",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        if (snapshot.pendingDecisions.isNotEmpty()) {
            item {
                Button(onClick = onOpenDecisions, modifier = Modifier.fillMaxWidth()) {
                    Text("Review ${snapshot.pendingDecisions.size} Clustered Captures")
                }
            }
        }
        items(snapshot.vaultItems, key = { it.id }) { item ->
            FocusCard(item = item, onClick = { onFocusItem(item) }, muted = true)
        }
    }
}

@Composable
private fun FocusModeScreen(
    item: FfiItem,
    onQuickCapture: () -> Unit,
    onExitWithBreadcrumb: (String, Boolean) -> Unit,
) {
    var elapsedSeconds by remember(item.id) { mutableLongStateOf(0L) }
    var showExitGate by remember { mutableStateOf(false) }
    var exitAsDone by remember { mutableStateOf(false) }

    LaunchedEffect(item.id) {
        while (true) {
            delay(1000)
            elapsedSeconds += 1
        }
    }

    val mins = elapsedSeconds / 60
    val secs = elapsedSeconds % 60

    Scaffold { padding ->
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
                Text(
                    text = "${lensLabel(item.domainLens)} FOCUS",
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.primary,
                )
                Text(
                    text = "%02d:%02d".format(mins, secs),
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
                Spacer(Modifier.height(12.dp))
                item.workspaceRef?.let {
                    Text(
                        text = "Workspace: $it",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(Modifier.height(6.dp))
                }
                item.riskiestBet?.let {
                    Text(
                        text = "Riskiest bet: $it",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(Modifier.height(6.dp))
                }
                item.breadcrumb?.let {
                    Text(
                        text = "Last breadcrumb: \"$it\"",
                        style = MaterialTheme.typography.bodyMedium,
                        fontStyle = FontStyle.Italic,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedButton(
                    onClick = onQuickCapture,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("Capture stray thought")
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
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Pause")
                    }
                    Button(
                        onClick = {
                            exitAsDone = true
                            showExitGate = true
                        },
                        modifier = Modifier.weight(1f),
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
            title = { Text("Single-Sentence Breadcrumb") },
            text = {
                Column {
                    Text(
                        text = "Where is your head at right now? (1 sentence for future you)",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(10.dp))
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
                    Text(if (exitAsDone) "Save & Finish" else "Save Breadcrumb")
                }
            },
            dismissButton = {
                TextButton(onClick = { showExitGate = false }) {
                    Text("Stay")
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
    snapshot: FfiDeskSnapshot,
    onSelectDayMode: (FfiDayMode) -> Unit,
    onSelectEnergy: (FfiEnergyLevel) -> Unit,
    onAcceptBlock: (Long) -> Unit,
    onVetoBlock: (Long) -> Unit,
    onStartDay: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("30-Second Morning Briefing") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Day Mode", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    FfiDayMode.entries.forEach { mode ->
                        FilterChip(
                            selected = snapshot.dayMode == mode,
                            onClick = { onSelectDayMode(mode) },
                            label = { Text(dayModeLabel(mode)) },
                        )
                    }
                }

                Text("Mental Energy", style = MaterialTheme.typography.labelLarge)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FfiEnergyLevel.entries.forEach { energy ->
                        FilterChip(
                            selected = snapshot.energyLevel == energy,
                            onClick = { onSelectEnergy(energy) },
                            label = { Text(energyLabel(energy)) },
                        )
                    }
                }

                if (snapshot.timeline.isNotEmpty()) {
                    Text("Proposed Blocks (Accept / Veto)", style = MaterialTheme.typography.labelLarge)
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
    dumps: List<FfiRawDump>,
    onTriage: (Long, FfiTriageState, FfiBucket?, FfiDomainLens?) -> Unit,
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
                text = "Decision Needed (${dumps.size})",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
            val top = dumps.firstOrNull()
            if (top == null) {
                Text("All clustered captures triaged.")
            } else {
                Card(modifier = Modifier.fillMaxWidth()) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text(top.content, style = MaterialTheme.typography.bodyLarge)
                        Spacer(Modifier.height(12.dp))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(
                                onClick = {
                                    onTriage(top.id, FfiTriageState.ACTION, FfiBucket.WORK, FfiDomainLens.MAKER)
                                },
                            ) {
                                Text("Make Active")
                            }
                            OutlinedButton(
                                onClick = {
                                    onTriage(top.id, FfiTriageState.FYI, null, null)
                                },
                            ) {
                                Text("Keep as FYI")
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
    defaultBucket: FfiBucket,
    onAdd: (String, FfiBucket, FfiDomainLens, FfiEnergyLevel, Int, Int, String?) -> Unit,
    onDismiss: () -> Unit,
) {
    var title by remember { mutableStateOf("") }
    var lens by remember { mutableStateOf(FfiDomainLens.MAKER) }
    var energy by remember { mutableStateOf(FfiEnergyLevel.STEADY) }
    var estMinutes by remember { mutableIntStateOf(60) }
    var cue by remember { mutableStateOf("") }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("New Vault Item") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(
                    value = title,
                    onValueChange = { title = it },
                    label = { Text("Title") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    FfiDomainLens.entries.forEach { l ->
                        FilterChip(
                            selected = lens == l,
                            onClick = { lens = l },
                            label = { Text(lensLabel(l)) },
                        )
                    }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    FfiEnergyLevel.entries.forEach { e ->
                        FilterChip(
                            selected = energy == e,
                            onClick = { energy = e },
                            label = { Text(energyLabel(e)) },
                        )
                    }
                }
                val cueLabel = when (lens) {
                    FfiDomainLens.MAKER -> "Workspace / repo (optional)"
                    FfiDomainLens.MANAGER -> "Waiting on (optional)"
                    FfiDomainLens.BET -> "1-line riskiest bet (optional)"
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
                onClick = { onAdd(title, defaultBucket, lens, energy, 2, estMinutes, cue) },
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

private fun dayModeLabel(mode: FfiDayMode): String = when (mode) {
    FfiDayMode.WORK_DAY -> "Work Day"
    FfiDayMode.FAMILY_DAY -> "Family Day"
    FfiDayMode.HOLIDAY -> "Holiday"
    FfiDayMode.REST_DAY -> "Rest Day"
}

private fun energyLabel(energy: FfiEnergyLevel): String = when (energy) {
    FfiEnergyLevel.DEEP -> "Deep"
    FfiEnergyLevel.STEADY -> "Steady"
    FfiEnergyLevel.LOW -> "Low"
}

private fun lensLabel(lens: FfiDomainLens): String = when (lens) {
    FfiDomainLens.MAKER -> "MAKER"
    FfiDomainLens.MANAGER -> "MANAGER"
    FfiDomainLens.BET -> "BET"
}

private fun formatTimeRange(startIso: String, endIso: String): String {
    val s = startIso.substringAfter('T', startIso).take(5)
    val e = endIso.substringAfter('T', endIso).take(5)
    return "$s–$e"
}
