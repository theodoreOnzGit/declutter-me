package com.dunblur.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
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
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.CornerRadius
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
    var showMainMenu by remember { mutableStateOf(false) }
    var showQuickCapture by remember { mutableStateOf(false) }
    var showDecisionSheet by remember { mutableStateOf(false) }
    var showAddItemDialog by remember { mutableStateOf(false) }
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(ui.toastMessage) {
        ui.toastMessage?.let { msg ->
            snackbarHostState.showSnackbar(msg)
            controller.clearToast()
        }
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
                    .fillMaxSize()
                    .widthIn(max = 460.dp),
            ) {
                val focused = ui.focusedItem
                if (focused != null) {
                    FocusModeScreen(
                        item = focused,
                        onQuickCapture = { showQuickCapture = true },
                        onExitWithBreadcrumb = { sentence, markDone ->
                            controller.exitFocusWithBreadcrumb(focused.id, sentence, markDone)
                        },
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
                                    IconButton(onClick = { showMainMenu = true }) {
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
                                            onFocusItem = { controller.enterFocus(it) },
                                            onOpenVault = { currentScreen = Screen.VAULT },
                                            onEmptySlotTap = { showAddItemDialog = true },
                                        )
                                        Screen.TIMELINE -> TimelineScreen(
                                            snapshot = snapshot,
                                            onAcceptBlock = { controller.acceptBlock(it) },
                                            onVetoBlock = { controller.vetoBlock(it) },
                                            onOpenBriefing = { controller.openBriefing() },
                                        )
                                        Screen.VAULT -> VaultScreen(
                                            snapshot = snapshot,
                                            onFocusItem = { controller.enterFocus(it) },
                                            onOpenAddItem = { showAddItemDialog = true },
                                            onSeedSample = { controller.seedSampleDay() },
                                            onOpenDecisions = { showDecisionSheet = true },
                                        )
                                    }
                                }
                            }
                        }
                    }

                    if (showMainMenu) {
                        MainMenuSheet(
                            currentScreen = currentScreen,
                            currentProfile = ui.profile,
                            currentTheme = ui.themePreference,
                            pendingDecisionCount = ui.snapshot?.pendingDecisions?.size ?: 0,
                            isEmptyVault = ui.snapshot?.let { it.topThree.isEmpty() && it.vaultItems.isEmpty() } ?: false,
                            onSelectScreen = { screen ->
                                currentScreen = screen
                                showMainMenu = false
                            },
                            onQuickCapture = { text ->
                                controller.captureRaw(text)
                                showMainMenu = false
                            },
                            onOpenBriefing = {
                                showMainMenu = false
                                controller.openBriefing()
                            },
                            onSelectProfile = { profile ->
                                controller.switchProfile(profile)
                                showMainMenu = false
                            },
                            onSelectTheme = { pref ->
                                controller.setThemePreference(pref)
                            },
                            onOpenDecisions = {
                                showMainMenu = false
                                showDecisionSheet = true
                            },
                            onSeedSample = {
                                showMainMenu = false
                                controller.seedSampleDay()
                            },
                            onDismiss = { showMainMenu = false },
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

    Box(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            verticalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                DeskSlot(
                    item = slot1,
                    onFocus = onFocusItem,
                    onEmptyTap = onEmptySlotTap,
                    modifier = Modifier
                        .weight(1f)
                        .aspectRatio(1f),
                )
                DeskSlot(
                    item = slot2,
                    onFocus = onFocusItem,
                    onEmptyTap = onEmptySlotTap,
                    modifier = Modifier
                        .weight(1f)
                        .aspectRatio(1f),
                )
            }
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                DeskSlot(
                    item = slot3,
                    onFocus = onFocusItem,
                    onEmptyTap = onEmptySlotTap,
                    modifier = Modifier
                        .weight(1f)
                        .aspectRatio(1f),
                )
                VaultSquareTile(
                    vaultItems = snapshot.vaultItems,
                    vaultCount = snapshot.vaultCount,
                    totalRawDumps = snapshot.totalRawDumps,
                    onClick = onOpenVault,
                    modifier = Modifier
                        .weight(1f)
                        .aspectRatio(1f),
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
    val contrastAlpha = item.freshness.coerceIn(0.42f, 1.0f)
    Card(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surface,
        ),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)),
        modifier = modifier.alpha(contrastAlpha),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(14.dp),
            verticalArrangement = Arrangement.SpaceBetween,
        ) {
            Surface(
                shape = RoundedCornerShape(6.dp),
                color = MaterialTheme.colorScheme.secondaryContainer,
            ) {
                Text(
                    text = "${lensLabel(item.domainLens)} · ${item.estMinutes}m",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.padding(horizontal = 7.dp, vertical = 3.dp),
                )
            }

            Text(
                text = item.title,
                style = MaterialTheme.typography.titleSmall,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurface,
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
            )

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
            } else {
                Spacer(Modifier.height(4.dp))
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
            text = "Open slot",
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.45f),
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
                            text = "○ Quiet vault",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.55f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    } else {
                        preview.forEach { item ->
                            Text(
                                text = "○ ${item.title}",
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

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun MainMenuSheet(
    currentScreen: Screen,
    currentProfile: VaultProfile,
    currentTheme: ThemePreference,
    pendingDecisionCount: Int,
    isEmptyVault: Boolean,
    onSelectScreen: (Screen) -> Unit,
    onQuickCapture: (String) -> Unit,
    onOpenBriefing: () -> Unit,
    onSelectProfile: (VaultProfile) -> Unit,
    onSelectTheme: (ThemePreference) -> Unit,
    onOpenDecisions: () -> Unit,
    onSeedSample: () -> Unit,
    onDismiss: () -> Unit,
) {
    var captureText by remember { mutableStateOf("") }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Screen.entries.forEach { screen ->
                    FilterChip(
                        selected = currentScreen == screen,
                        onClick = { onSelectScreen(screen) },
                        label = { Text(screen.label) },
                        modifier = Modifier.weight(1f),
                    )
                }
            }

            OutlinedTextField(
                value = captureText,
                onValueChange = { captureText = it },
                placeholder = { Text("Quick capture to vault...") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(
                    onDone = {
                        if (captureText.isNotBlank()) onQuickCapture(captureText)
                    },
                ),
                trailingIcon = {
                    if (captureText.isNotBlank()) {
                        TextButton(onClick = { onQuickCapture(captureText) }) {
                            Text("Save")
                        }
                    }
                },
                modifier = Modifier.fillMaxWidth(),
            )

            HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.25f))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedButton(
                    onClick = onOpenBriefing,
                    modifier = Modifier.weight(1f),
                ) {
                    Text("Morning Briefing")
                }
                if (pendingDecisionCount > 0) {
                    Button(
                        onClick = onOpenDecisions,
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Decide ($pendingDecisionCount)")
                    }
                } else if (isEmptyVault) {
                    OutlinedButton(
                        onClick = onSeedSample,
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Sample Day")
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Vault Profile",
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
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
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    ThemePreference.entries.forEach { pref ->
                        FilterChip(
                            selected = currentTheme == pref,
                            onClick = { onSelectTheme(pref) },
                            label = { Text(pref.label) },
                        )
                    }
                }
            }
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
                                TimelineKind.HARD_ANCHOR -> "ANCHOR"
                                TimelineKind.FLUID_ACCEPTED -> "ACCEPTED"
                                TimelineKind.FLUID_DRAFT -> "PROPOSED"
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
                    text = "${snapshot.totalRawDumps} raw captures · ${snapshot.vaultCount} parked / waiting",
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
                    Text("Review ${snapshot.pendingDecisions.size} Clustered Captures")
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
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.35f)),
        modifier = Modifier
            .fillMaxWidth()
            .alpha(item.freshness.coerceIn(0.45f, 0.9f))
            .clickable(onClick = onClick),
    ) {
        Column(modifier = Modifier.padding(14.dp)) {
            Text(
                text = "${lensLabel(item.domainLens)} · ${item.estMinutes}m",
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
                        text = "${lensLabel(item.domainLens)} FOCUS",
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
                        text = "Workspace: $it",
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
                        text = "Riskiest bet: $it",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                    Spacer(Modifier.height(6.dp))
                }
                item.breadcrumb?.takeIf { it.isNotBlank() }?.let {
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
        title = { Text("30-Second Morning Briefing") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text("Day Mode", style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    DayMode.entries.forEach { mode ->
                        FilterChip(
                            selected = snapshot.dayMode == mode,
                            onClick = { onSelectDayMode(mode) },
                            label = { Text(dayModeLabel(mode)) },
                        )
                    }
                }

                Text("Mental Energy", style = MaterialTheme.typography.labelLarge)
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
                                    onTriage(top.id, TriageState.ACTION, Bucket.WORK, DomainLens.MAKER)
                                },
                            ) {
                                Text("Make Active")
                            }
                            OutlinedButton(
                                onClick = {
                                    onTriage(top.id, TriageState.FYI, null, null)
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
    defaultBucket: Bucket,
    onAdd: (String, Bucket, DomainLens, EnergyLevel, Int, Int, String?) -> Unit,
    onDismiss: () -> Unit,
) {
    var title by remember { mutableStateOf("") }
    var lens by remember { mutableStateOf(DomainLens.MAKER) }
    var energy by remember { mutableStateOf(EnergyLevel.STEADY) }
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
                    DomainLens.entries.forEach { l ->
                        FilterChip(
                            selected = lens == l,
                            onClick = { lens = l },
                            label = { Text(lensLabel(l)) },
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
                    DomainLens.MAKER -> "Workspace / repo (optional)"
                    DomainLens.MANAGER -> "Waiting on (optional)"
                    DomainLens.BET -> "1-line riskiest bet (optional)"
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

private fun lensLabel(lens: DomainLens): String = when (lens) {
    DomainLens.MAKER -> "MAKER"
    DomainLens.MANAGER -> "MANAGER"
    DomainLens.BET -> "BET"
}

private fun formatTimeRange(startIso: String, endIso: String): String {
    val s = startIso.substringAfter('T', startIso).take(5)
    val e = endIso.substringAfter('T', endIso).take(5)
    return "$s–$e"
}
