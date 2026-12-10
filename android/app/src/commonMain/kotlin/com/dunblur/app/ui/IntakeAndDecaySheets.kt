package com.dunblur.app.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.dunblur.app.ClarificationQuestionModel
import com.dunblur.app.DecayReviewPromptModel
import com.dunblur.app.IntakeOutcomeModel
import com.dunblur.app.RecycleBinEntryModel
import com.dunblur.app.RetentionChoiceModel
import kotlinx.coroutines.launch

/**
 * Phase 1 AI-Assisted Auto-Create Node Intake (#27, #30):
 * Prompt (text / zero-typing suggestion chips) → Optional Claude-style MCQ clarifier →
 * Immediate UNREVIEWED auto-creation on the Project Map (no manual Accept/Discard gate).
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun IntakeNodeSheet(
    scopedParentTitle: String?,
    scopedParentId: Long?,
    suggestions: List<String>,
    onSubmitIntake: suspend (String, Long?, Map<String, String>) -> IntakeOutcomeModel,
    onAutoCreated: (Long) -> Unit,
    onDismiss: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    var promptText by remember { mutableStateOf("") }
    var photoAttached by remember { mutableStateOf(false) }
    var questions by remember { mutableStateOf<List<ClarificationQuestionModel>>(emptyList()) }
    var answers by remember { mutableStateOf<Map<String, String>>(emptyMap()) }
    var otherInputs by remember { mutableStateOf<Map<String, String>>(emptyMap()) }
    var showOtherFor by remember { mutableStateOf<Set<String>>(emptySet()) }
    var busy by remember { mutableStateOf(false) }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(
                text = if (questions.isEmpty()) "Add to Project Map" else "Quick clarification",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )

            if (scopedParentTitle != null) {
                Surface(
                    shape = RoundedCornerShape(8.dp),
                    color = MaterialTheme.colorScheme.secondaryContainer,
                ) {
                    Text(
                        text = "Under: $scopedParentTitle",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSecondaryContainer,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                    )
                }
            }

            if (questions.isEmpty()) {
                OutlinedTextField(
                    value = promptText,
                    onValueChange = { promptText = it },
                    placeholder = { Text("Drop a thought, project, or rough task...") },
                    minLines = 2,
                    maxLines = 4,
                    modifier = Modifier.fillMaxWidth(),
                )

                // Zero-typing suggestion chips from recent vault / raw notes
                if (promptText.isBlank() && suggestions.isNotEmpty()) {
                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(
                            text = "Or tap a recent note",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            suggestions.take(3).forEach { chip ->
                                Surface(
                                    shape = RoundedCornerShape(999.dp),
                                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(999.dp))
                                        .clickable { promptText = chip },
                                ) {
                                    Text(
                                        text = chip,
                                        style = MaterialTheme.typography.labelMedium,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                                    )
                                }
                            }
                        }
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    FilterChip(
                        selected = photoAttached,
                        onClick = { photoAttached = !photoAttached },
                        label = { Text(if (photoAttached) "Photo attached" else "+ Photo note") },
                    )
                    Button(
                        enabled = promptText.isNotBlank() && !busy,
                        onClick = {
                            busy = true
                            scope.launch {
                                val textWithAttachment = if (photoAttached) {
                                    "${promptText.trim()} [photo]"
                                } else {
                                    promptText.trim()
                                }
                                when (val out = onSubmitIntake(textWithAttachment, scopedParentId, emptyMap())) {
                                    is IntakeOutcomeModel.NeedsClarification -> {
                                        questions = out.questions
                                        busy = false
                                    }
                                    is IntakeOutcomeModel.AutoCreated -> {
                                        busy = false
                                        onAutoCreated(out.itemId)
                                    }
                                }
                            }
                        },
                    ) {
                        Text("Create on Map")
                    }
                }
            } else {
                // Step 2: Claude-style MCQ follow-ups
                questions.forEach { q ->
                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(
                            text = q.prompt,
                            style = MaterialTheme.typography.bodyMedium,
                            fontWeight = FontWeight.Medium,
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            q.options.forEach { opt ->
                                FilterChip(
                                    selected = answers[q.id] == opt && q.id !in showOtherFor,
                                    onClick = {
                                        showOtherFor = showOtherFor - q.id
                                        answers = answers + (q.id to opt)
                                    },
                                    label = { Text(opt) },
                                )
                            }
                            if (q.allowOther) {
                                FilterChip(
                                    selected = q.id in showOtherFor,
                                    onClick = { showOtherFor = showOtherFor + q.id },
                                    label = { Text("Other…") },
                                )
                            }
                        }
                        if (q.id in showOtherFor) {
                            OutlinedTextField(
                                value = otherInputs[q.id].orEmpty(),
                                onValueChange = { txt ->
                                    otherInputs = otherInputs + (q.id to txt)
                                    answers = answers + (q.id to txt)
                                },
                                placeholder = { Text("Type custom answer...") },
                                singleLine = true,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    OutlinedButton(
                        onClick = { questions = emptyList() },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Back")
                    }
                    Button(
                        enabled = !busy,
                        onClick = {
                            busy = true
                            scope.launch {
                                val out = onSubmitIntake(promptText.trim(), scopedParentId, answers)
                                busy = false
                                if (out is IntakeOutcomeModel.AutoCreated) {
                                    onAutoCreated(out.itemId)
                                }
                            }
                        },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Create Node")
                    }
                }
            }
        }
    }
}

/**
 * Decay-by-Default Review Sheet (#30):
 * - 7-day UNREVIEWED check: "Is this still important?" (No → Recycle Bin | Yes → Active 60d)
 * - 60-day ACTIVE retention check: Delete | Defer 60d | Defer 2y | Make Permanent
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DecayReviewSheet(
    prompts: List<DecayReviewPromptModel>,
    onResolveUnreviewed: (Long, Boolean) -> Unit,
    onResolveRetention: (Long, RetentionChoiceModel) -> Unit,
    onDismiss: () -> Unit,
) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Text(
                text = "Items due for review",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
            Text(
                text = "Keep what still matters; let the rest fade cleanly to the Recycle Bin.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )

            if (prompts.isEmpty()) {
                Text(
                    text = "All caught up — nothing due for review.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                prompts.forEach { p ->
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = MaterialTheme.colorScheme.surface,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Column(
                            modifier = Modifier.padding(14.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            Text(
                                text = p.title,
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.Medium,
                            )
                            Text(
                                text = if (p.isUnreviewed7Day) {
                                    "Unseen for ${p.ageDays} days — is this still important?"
                                } else {
                                    "Reached 60-day retention — keep or let it decay?"
                                },
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                            if (p.isUnreviewed7Day) {
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    OutlinedButton(
                                        onClick = { onResolveUnreviewed(p.itemId, false) },
                                        modifier = Modifier.weight(1f),
                                    ) {
                                        Text("No, recycle")
                                    }
                                    Button(
                                        onClick = { onResolveUnreviewed(p.itemId, true) },
                                        modifier = Modifier.weight(1f),
                                    ) {
                                        Text("Yes, keep 60d")
                                    }
                                }
                            } else {
                                FlowRow(
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    verticalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    OutlinedButton(onClick = { onResolveRetention(p.itemId, RetentionChoiceModel.DELETE) }) {
                                        Text("Delete")
                                    }
                                    OutlinedButton(onClick = { onResolveRetention(p.itemId, RetentionChoiceModel.DEFER_60D) }) {
                                        Text("Defer 60d")
                                    }
                                    OutlinedButton(onClick = { onResolveRetention(p.itemId, RetentionChoiceModel.DEFER_2Y) }) {
                                        Text("Defer 2y")
                                    }
                                    Button(onClick = { onResolveRetention(p.itemId, RetentionChoiceModel.MAKE_PERMANENT) }) {
                                        Text("Permanent")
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

/**
 * Quiet Recycle Bin Sheet (#30):
 * Recoverable for 30 days with one-tap Restore and Empty Now.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RecycleBinSheet(
    entries: List<RecycleBinEntryModel>,
    onRestore: (Long) -> Unit,
    onEmptyNow: () -> Unit,
    onDismiss: () -> Unit,
) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Recycle Bin",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                if (entries.isNotEmpty()) {
                    TextButton(onClick = onEmptyNow) {
                        Text("Empty Now", color = MaterialTheme.colorScheme.error)
                    }
                }
            }
            Text(
                text = "Deleted notes stay recoverable for 30 days before permanent removal.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )

            if (entries.isEmpty()) {
                Spacer(Modifier.height(4.dp))
                Text(
                    text = "Recycle Bin is empty.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                entries.forEach { entry ->
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = MaterialTheme.colorScheme.surface,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 14.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = entry.title,
                                    style = MaterialTheme.typography.bodyMedium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "${entry.daysRemaining}d until permanent delete",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            TextButton(onClick = { onRestore(entry.itemId) }) {
                                Text("Restore")
                            }
                        }
                    }
                }
            }
        }
    }
}
