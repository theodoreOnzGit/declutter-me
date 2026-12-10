package com.dunblur.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.dunblur.app.DomainLens
import com.dunblur.app.ItemModel
import com.dunblur.app.LifecycleStateModel
import com.dunblur.app.NodeCardState
import com.dunblur.app.RetentionChoiceModel

/**
 * Minimal 3-element Node Card (#32) with LSP auto-highlighted links & browser-style ← / → history (#33):
 * 1. Inline-editable Title (auto-saves on blur/change)
 * 2. Clickable Parent Path segments + quiet ✎ re-parent trigger
 * 3. Inline-editable Note with LSP-highlighted tappable symbols (Go to Definition)
 * Secondary controls live inside the top-right `[ ⋯ ]` overflow menu.
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun NodeCardScreen(
    cardState: NodeCardState,
    allItems: List<ItemModel>,
    canGoBack: Boolean,
    canGoForward: Boolean,
    onGoBack: () -> Unit,
    onGoForward: () -> Unit,
    onClose: () -> Unit,
    onNavigateToNode: (Long) -> Unit,
    onSaveTitleAndNote: (Long, String, String) -> Unit,
    onReparent: (Long, Long?) -> Unit,
    onUpdateAliases: (Long, List<String>) -> Unit,
    onTogglePinToDesk: (Long) -> Unit,
    onResolveRetention: (Long, RetentionChoiceModel) -> Unit,
    onKillBet: (Long, String) -> Unit,
    onStartFocus: (ItemModel) -> Unit,
) {
    val item = cardState.item
    var titleText by remember(item.id) { mutableStateOf(item.title) }
    var noteText by remember(item.id) { mutableStateOf(item.breadcrumb.orEmpty()) }
    var editingNote by remember(item.id) { mutableStateOf(item.breadcrumb.isNullOrBlank()) }
    val noteFocusRequester = remember { FocusRequester() }

    var showOverflowMenu by remember { mutableStateOf(false) }
    var showDecayDialog by remember { mutableStateOf(false) }
    var showAliasesDialog by remember { mutableStateOf(false) }
    var showReparentDialog by remember { mutableStateOf(false) }
    var showKillBetDialog by remember { mutableStateOf(false) }

    // Keep local fields synced when backend updates external fields
    LaunchedEffect(item.id, item.title, item.breadcrumb) {
        if (titleText != item.title) titleText = item.title
        if (!editingNote && noteText != item.breadcrumb.orEmpty()) {
            noteText = item.breadcrumb.orEmpty()
        }
    }

    LaunchedEffect(editingNote) {
        if (editingNote) {
            noteFocusRequester.requestFocus()
        }
    }

    val decaySummary = when (item.lifecycleState) {
        LifecycleStateModel.PERMANENT -> "Permanent"
        LifecycleStateModel.UNREVIEWED -> "Unreviewed · 60d timer starts on view"
        LifecycleStateModel.RECYCLE_BIN -> "In Recycle Bin"
        LifecycleStateModel.ACTIVE -> {
            val days = item.daysUntilExpiry ?: 60
            if (days <= 0) "Due for review" else "${days}d left"
        }
    }

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            TopAppBar(
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.background,
                ),
                navigationIcon = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        IconButton(onClick = onGoBack, enabled = canGoBack) {
                            Icon(
                                imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                                contentDescription = "Back in history",
                                tint = if (canGoBack) {
                                    MaterialTheme.colorScheme.onSurface
                                } else {
                                    MaterialTheme.colorScheme.onSurface.copy(alpha = 0.28f)
                                },
                            )
                        }
                        IconButton(onClick = onGoForward, enabled = canGoForward) {
                            Icon(
                                imageVector = Icons.AutoMirrored.Rounded.ArrowForward,
                                contentDescription = "Forward in history",
                                tint = if (canGoForward) {
                                    MaterialTheme.colorScheme.onSurface
                                } else {
                                    MaterialTheme.colorScheme.onSurface.copy(alpha = 0.28f)
                                },
                            )
                        }
                    }
                },
                title = {},
                actions = {
                    IconButton(onClick = onClose) {
                        Icon(
                            imageVector = Icons.Default.Close,
                            contentDescription = "Close card",
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Box {
                        IconButton(onClick = { showOverflowMenu = true }) {
                            Icon(
                                imageVector = Icons.Rounded.MoreVert,
                                contentDescription = "More options",
                                tint = MaterialTheme.colorScheme.onSurface,
                            )
                        }
                        DropdownMenu(
                            expanded = showOverflowMenu,
                            onDismissRequest = { showOverflowMenu = false },
                        ) {
                            DropdownMenuItem(
                                text = {
                                    Text(if (item.pinned) "Move to Vault" else "Pin to Desk")
                                },
                                onClick = {
                                    showOverflowMenu = false
                                    onTogglePinToDesk(item.id)
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Retention · $decaySummary") },
                                onClick = {
                                    showOverflowMenu = false
                                    showDecayDialog = true
                                },
                            )
                            DropdownMenuItem(
                                text = {
                                    Text("Linked names & backlinks (${cardState.backlinks.size})")
                                },
                                onClick = {
                                    showOverflowMenu = false
                                    showAliasesDialog = true
                                },
                            )
                            DropdownMenuItem(
                                text = { Text("Start Focus Timer") },
                                onClick = {
                                    showOverflowMenu = false
                                    onStartFocus(item)
                                },
                            )
                            if (item.domainLens == DomainLens.BET) {
                                DropdownMenuItem(
                                    text = { Text("Close experiment…") },
                                    onClick = {
                                        showOverflowMenu = false
                                        showKillBetDialog = true
                                    },
                                )
                            }
                            HorizontalDivider()
                            DropdownMenuItem(
                                text = {
                                    Text(
                                        text = "Move to Recycle Bin",
                                        color = MaterialTheme.colorScheme.error,
                                    )
                                },
                                onClick = {
                                    showOverflowMenu = false
                                    onResolveRetention(item.id, RetentionChoiceModel.DELETE)
                                },
                            )
                        }
                    }
                },
            )
        },
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            // Element 1: Inline-Editable Title (auto-saves on blur)
            BasicTextField(
                value = titleText,
                onValueChange = { titleText = it },
                textStyle = MaterialTheme.typography.headlineSmall.copy(
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface,
                ),
                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                modifier = Modifier
                    .fillMaxWidth()
                    .onFocusChanged { fs ->
                        if (!fs.isFocused && titleText.isNotBlank() && titleText != item.title) {
                            onSaveTitleAndNote(item.id, titleText, noteText)
                        }
                    },
                decorationBox = { inner ->
                    if (titleText.isEmpty()) {
                        Text(
                            text = "Untitled note",
                            style = MaterialTheme.typography.headlineSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.45f),
                        )
                    }
                    inner()
                },
            )

            // Element 2: Clickable Parent Path + clear Move trigger
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Surface(
                    shape = RoundedCornerShape(8.dp),
                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.7f),
                    modifier = Modifier.defaultMinSize(minHeight = 36.dp),
                ) {
                    Text(
                        text = humanLensLabel(item.domainLens),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(horizontal = 11.dp, vertical = 8.dp),
                    )
                }

                cardState.parentPath.forEach { seg ->
                    Text(
                        text = "/",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.5f),
                        modifier = Modifier.align(Alignment.CenterVertically),
                    )
                    Surface(
                        shape = RoundedCornerShape(8.dp),
                        color = MaterialTheme.colorScheme.secondaryContainer,
                        modifier = Modifier
                            .defaultMinSize(minHeight = 36.dp)
                            .clip(RoundedCornerShape(8.dp))
                            .clickable { onNavigateToNode(seg.itemId) },
                    ) {
                        Text(
                            text = seg.title,
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.padding(horizontal = 11.dp, vertical = 8.dp),
                        )
                    }
                }

                Surface(
                    shape = RoundedCornerShape(8.dp),
                    color = MaterialTheme.colorScheme.surface,
                    modifier = Modifier
                        .defaultMinSize(minHeight = 36.dp)
                        .clip(RoundedCornerShape(8.dp))
                        .clickable { showReparentDialog = true },
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 11.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Default.Edit,
                            contentDescription = "Move under parent",
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(14.dp),
                        )
                        Text(
                            text = "Move",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }

            // Quiet single-line lens context cue (#5)
            val lensCue = item.workspaceRef?.takeIf { it.isNotBlank() }?.let { "Project: $it" }
                ?: item.waitingOn?.takeIf { it.isNotBlank() }?.let { "Waiting on: $it" }
                ?: item.riskiestBet?.takeIf { it.isNotBlank() }?.let { "Key question: $it" }
            if (lensCue != null) {
                Text(
                    text = lensCue,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.primary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            // Element 3: Inline-Editable Note with LSP Auto-Highlighted Links
            if (editingNote) {
                var hadNoteFocus by remember(item.id, editingNote) { mutableStateOf(false) }
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = MaterialTheme.colorScheme.surface,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.primary.copy(alpha = 0.4f)),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        BasicTextField(
                            value = noteText,
                            onValueChange = { noteText = it },
                            minLines = 3,
                            textStyle = MaterialTheme.typography.bodyLarge.copy(
                                color = MaterialTheme.colorScheme.onSurface,
                            ),
                            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                            modifier = Modifier
                                .fillMaxWidth()
                                .focusRequester(noteFocusRequester)
                                .padding(16.dp)
                                .onFocusChanged { fs ->
                                    if (fs.isFocused) {
                                        hadNoteFocus = true
                                    } else if (hadNoteFocus) {
                                        onSaveTitleAndNote(item.id, titleText.ifBlank { item.title }, noteText)
                                        if (noteText.isNotBlank()) editingNote = false
                                    }
                                },
                            decorationBox = { inner ->
                                Box(modifier = Modifier.fillMaxWidth()) {
                                    if (noteText.isEmpty()) {
                                        Text(
                                            text = "Write freely… the first line becomes your Desk breadcrumb.",
                                            style = MaterialTheme.typography.bodyLarge,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.55f),
                                        )
                                    }
                                    inner()
                                }
                            },
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.End,
                    ) {
                        TextButton(
                            onClick = {
                                onSaveTitleAndNote(item.id, titleText.ifBlank { item.title }, noteText)
                                editingNote = false
                            },
                        ) {
                            Text("Done editing")
                        }
                    }
                }
            } else {
                val primaryColor = MaterialTheme.colorScheme.primary
                val highlightBg = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.55f)
                val annotated = remember(noteText, cardState.symbolSpans, primaryColor, highlightBg) {
                    buildAnnotatedString {
                        append(noteText)
                        for (span in cardState.symbolSpans) {
                            if (span.startIndex >= 0 && span.endIndex <= noteText.length && span.startIndex < span.endIndex) {
                                addLink(
                                    clickable = LinkAnnotation.Clickable(
                                        tag = "node-${span.targetItemId}",
                                        styles = TextLinkStyles(
                                            style = SpanStyle(
                                                color = primaryColor,
                                                background = highlightBg,
                                                fontWeight = FontWeight.Medium,
                                                textDecoration = TextDecoration.Underline,
                                            ),
                                        ),
                                        linkInteractionListener = {
                                            onNavigateToNode(span.targetItemId)
                                        },
                                    ),
                                    start = span.startIndex,
                                    end = span.endIndex,
                                )
                            }
                        }
                    }
                }

                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = MaterialTheme.colorScheme.surface,
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(14.dp))
                        .clickable { editingNote = true },
                ) {
                    Column(
                        modifier = Modifier.padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Text(
                            text = annotated,
                            style = MaterialTheme.typography.bodyLarge,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = if (cardState.symbolSpans.isNotEmpty()) {
                                    "${cardState.symbolSpans.size} linked mention${if (cardState.symbolSpans.size == 1) "" else "s"} · tap a link to jump"
                                } else {
                                    "Tap note to edit"
                                },
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f),
                            )
                            TextButton(onClick = { editingNote = true }) {
                                Text("Edit")
                            }
                        }
                    }
                }
            }
        }
    }

    if (showDecayDialog) {
        AlertDialog(
            onDismissRequest = { showDecayDialog = false },
            title = { Text("Retention · $decaySummary") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = "Notes fade automatically unless you choose to keep them.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    OutlinedButton(
                        onClick = {
                            onResolveRetention(item.id, RetentionChoiceModel.DEFER_60D)
                            showDecayDialog = false
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text("Defer +60 days")
                    }
                    OutlinedButton(
                        onClick = {
                            onResolveRetention(item.id, RetentionChoiceModel.DEFER_2Y)
                            showDecayDialog = false
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text("Defer +2 years")
                    }
                    OutlinedButton(
                        onClick = {
                            onResolveRetention(item.id, RetentionChoiceModel.MAKE_PERMANENT)
                            showDecayDialog = false
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text("Make Permanent (no expiry)")
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { showDecayDialog = false }) { Text("Close") }
            },
        )
    }

    if (showAliasesDialog) {
        var aliasInput by remember(item.id, item.aliases) {
            mutableStateOf(item.aliases.joinToString(", "))
        }
        AlertDialog(
            onDismissRequest = { showAliasesDialog = false },
            title = { Text("Aliases & References") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    OutlinedTextField(
                        value = aliasInput,
                        onValueChange = { aliasInput = it },
                        label = { Text("Synonyms (comma-separated)") },
                        placeholder = { Text("e.g. Turso, vector benchmark") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Text(
                        text = "Referenced by (${cardState.backlinks.size})",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    if (cardState.backlinks.isEmpty()) {
                        Text(
                            text = "No other notes mention this yet.",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f),
                        )
                    } else {
                        cardState.backlinks.forEach { ref ->
                            Surface(
                                shape = RoundedCornerShape(10.dp),
                                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .clickable {
                                        showAliasesDialog = false
                                        onNavigateToNode(ref.sourceItemId)
                                    },
                            ) {
                                Column(modifier = Modifier.padding(10.dp)) {
                                    Text(
                                        text = ref.sourceTitle,
                                        style = MaterialTheme.typography.labelLarge,
                                        color = MaterialTheme.colorScheme.primary,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    if (ref.snippet.isNotBlank()) {
                                        Text(
                                            text = ref.snippet,
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        val parsed = aliasInput.split(",").map { it.trim() }.filter { it.length >= 3 }
                        onUpdateAliases(item.id, parsed)
                        showAliasesDialog = false
                    },
                ) {
                    Text("Save Aliases")
                }
            },
            dismissButton = {
                TextButton(onClick = { showAliasesDialog = false }) { Text("Cancel") }
            },
        )
    }

    if (showReparentDialog) {
        var filterQuery by remember { mutableStateOf("") }
        val candidates = remember(allItems, item.id, filterQuery) {
            val q = filterQuery.trim().lowercase()
            allItems.filter { it.id != item.id }
                .filter { q.isEmpty() || it.title.lowercase().contains(q) }
                .take(6)
        }
        AlertDialog(
            onDismissRequest = { showReparentDialog = false },
            title = { Text("Move under parent") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(
                        value = filterQuery,
                        onValueChange = { filterQuery = it },
                        placeholder = { Text("Search parent node...") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    OutlinedButton(
                        onClick = {
                            onReparent(item.id, null)
                            showReparentDialog = false
                        },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text("Top level (no parent)")
                    }
                    candidates.forEach { cand ->
                        Surface(
                            shape = RoundedCornerShape(10.dp),
                            color = if (item.parentId == cand.id) {
                                MaterialTheme.colorScheme.primaryContainer
                            } else {
                                MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f)
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(10.dp))
                                .clickable {
                                    onReparent(item.id, cand.id)
                                    showReparentDialog = false
                                },
                        ) {
                            Text(
                                text = cand.title,
                                style = MaterialTheme.typography.bodyMedium,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                            )
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { showReparentDialog = false }) { Text("Cancel") }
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
                TextButton(onClick = { showKillBetDialog = false }) { Text("Cancel") }
            },
        )
    }
}
