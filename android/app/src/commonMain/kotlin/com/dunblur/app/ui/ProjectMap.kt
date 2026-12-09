package com.dunblur.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import com.dunblur.app.DeskSnapshotModel
import com.dunblur.app.DomainLens
import com.dunblur.app.ItemModel
import com.dunblur.app.LifecycleStateModel
import com.dunblur.app.VaultProfile
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin

private enum class MapNodeKind { ROOT, CLUSTER, ITEM }

private data class MapNode(
    val id: String,
    val label: String,
    val kind: MapNodeKind,
    val clusterLens: DomainLens? = null,
    val item: ItemModel? = null,
    val children: List<MapNode> = emptyList(),
)

private data class PlacedNode(
    val node: MapNode,
    val x: Float,
    val y: Float,
    val parentX: Float?,
    val parentY: Float?,
    val ring: Int,
)

private data class FuzzySearchResult(
    val id: String,
    val label: String,
    val subtitle: String,
    val score: Int,
    val clusterId: String?,
    val item: ItemModel?,
)

/**
 * Interactive radial Project Map (#24) with top fuzzy-find search bar (#25):
 * - Capped at 2 rings from focused center (Center → Priority Cluster → Subnode).
 * - Touch pan & pinch-to-zoom with subtle `← Back` / `Reset` chip.
 * - Tap any cluster to smoothly drill in; tap center node to step back up; tap leaf task to open.
 * - Top fuzzy-find search bar returning 3–5 capped results.
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun ProjectMapSection(
    profile: VaultProfile,
    snapshot: DeskSnapshotModel,
    onOpenItem: (ItemModel) -> Unit,
    onLaunchIntake: (parentId: Long?, parentTitle: String?) -> Unit,
    onOpenDecayReview: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val allItems = remember(snapshot) { snapshot.topThree + snapshot.vaultItems }
    val rootNode = remember(profile, allItems) { buildMapTree(profile, allItems) }

    var focusedClusterId by remember(profile) { mutableStateOf<String?>(null) }
    var highlightedNodeId by remember { mutableStateOf<String?>(null) }
    var searchQuery by remember { mutableStateOf("") }

    var panOffset by remember { mutableStateOf(Offset.Zero) }
    var zoom by remember { mutableFloatStateOf(1f) }

    val centerNode = remember(rootNode, focusedClusterId) {
        if (focusedClusterId == null) {
            rootNode
        } else {
            rootNode.children.find { it.id == focusedClusterId } ?: rootNode
        }
    }

    val searchResults = remember(searchQuery, rootNode, allItems) {
        runFuzzySearch(searchQuery, rootNode, allItems, limit = 5)
    }

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        // 1. Top Fuzzy-Find Search Bar (#25) + subtle + button for AI Node Creation (#27)
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = searchQuery,
                onValueChange = { searchQuery = it },
                placeholder = { Text("Search projects, tasks, notes...") },
                singleLine = true,
                modifier = Modifier.weight(1f),
            )
            Surface(
                shape = RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.secondaryContainer,
            ) {
                IconButton(onClick = { onLaunchIntake(null, null) }) {
                    Icon(
                        imageVector = Icons.Default.Add,
                        contentDescription = "Add node to map",
                        tint = MaterialTheme.colorScheme.onSecondaryContainer,
                    )
                }
            }
        }

        // Subtle non-intrusive Decay Review chip inside drawer (#30)
        if (snapshot.dueDecayReviews.isNotEmpty()) {
            val count = snapshot.dueDecayReviews.size
            Surface(
                shape = RoundedCornerShape(10.dp),
                color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.72f),
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(10.dp))
                    .clickable(onClick = onOpenDecayReview),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp, vertical = 7.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "$count item${if (count == 1) "" else "s"} due for review",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onPrimaryContainer,
                    )
                    Text(
                        text = "Review →",
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
            }
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f),
        ) {
            // 2. Radial Node-and-Spoke Canvas (#24)
            BoxWithConstraints(
                modifier = Modifier
                    .fillMaxSize()
                    .clip(RoundedCornerShape(16.dp))
                    .background(MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.45f))
                    .pointerInput(Unit) {
                        detectTapGestures(
                            onLongPress = { onLaunchIntake(null, null) },
                        )
                    }
                    .pointerInput(Unit) {
                        detectTransformGestures { _, pan, gestureZoom, _ ->
                            zoom = (zoom * gestureZoom).coerceIn(0.7f, 2.0f)
                            panOffset += pan
                        }
                    },
            ) {
                val density = LocalDensity.current
                val widthPx = with(density) { maxWidth.toPx() }
                val heightPx = with(density) { maxHeight.toPx() }
                val centerX = widthPx / 2f + panOffset.x
                val centerY = heightPx / 2f + panOffset.y
                val baseRadius = (minOf(widthPx, heightPx) * 0.28f) * zoom

                val placed = remember(centerNode, centerX, centerY, baseRadius) {
                    layoutRadialTwoRings(centerNode, centerX, centerY, baseRadius)
                }

                val spokeColor = MaterialTheme.colorScheme.outline.copy(alpha = 0.55f)
                Canvas(modifier = Modifier.fillMaxSize()) {
                    for (p in placed) {
                        if (p.parentX != null && p.parentY != null) {
                            drawLine(
                                color = spokeColor,
                                start = Offset(p.parentX, p.parentY),
                                end = Offset(p.x, p.y),
                                strokeWidth = if (p.ring == 1) 2.2f else 1.5f,
                            )
                        }
                    }
                }

                for (p in placed) {
                    val isHighlighted = highlightedNodeId == p.node.id
                    val isCenter = p.ring == 0
                    val isCluster = p.node.kind == MapNodeKind.CLUSTER
                    val isUnreviewed = p.node.item?.lifecycleState == LifecycleStateModel.UNREVIEWED
                    val containerColor = when {
                        isHighlighted -> MaterialTheme.colorScheme.primary
                        isCenter -> MaterialTheme.colorScheme.primaryContainer
                        isUnreviewed -> MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.78f)
                        isCluster -> MaterialTheme.colorScheme.surface
                        else -> MaterialTheme.colorScheme.surface.copy(alpha = 0.92f)
                    }
                    val contentColor = when {
                        isHighlighted -> MaterialTheme.colorScheme.onPrimary
                        isCenter -> MaterialTheme.colorScheme.onPrimaryContainer
                        isUnreviewed -> MaterialTheme.colorScheme.onSurfaceVariant
                        else -> MaterialTheme.colorScheme.onSurface
                    }
                    val borderColor = when {
                        isHighlighted -> MaterialTheme.colorScheme.primary
                        isCenter || isCluster -> MaterialTheme.colorScheme.primary.copy(alpha = 0.55f)
                        else -> MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)
                    }
                    val maxNodeWidth = when (p.ring) {
                        0 -> 112.dp
                        1 -> 104.dp
                        else -> 92.dp
                    }
                    val halfW = with(density) { (maxNodeWidth / 2).toPx() }
                    val halfH = with(density) { 18.dp.toPx() }
                    val nodeShape = RoundedCornerShape(if (isCenter) 999.dp else 12.dp)

                    Box(
                        modifier = Modifier
                            .offset {
                                IntOffset(
                                    (p.x - halfW).roundToInt(),
                                    (p.y - halfH).roundToInt(),
                                )
                            }
                            .widthIn(min = 60.dp, max = maxNodeWidth)
                            .alpha(if (isUnreviewed) 0.82f else 1f)
                            .clip(nodeShape)
                            .background(containerColor)
                            .combinedClickable(
                                onClick = {
                                    highlightedNodeId = p.node.id
                                    when (p.node.kind) {
                                        MapNodeKind.ROOT -> {
                                            focusedClusterId = null
                                            panOffset = Offset.Zero
                                            zoom = 1f
                                        }
                                        MapNodeKind.CLUSTER -> {
                                            if (focusedClusterId == p.node.id) {
                                                focusedClusterId = null
                                            } else {
                                                focusedClusterId = p.node.id
                                            }
                                            panOffset = Offset.Zero
                                            zoom = 1f
                                        }
                                        MapNodeKind.ITEM -> {
                                            p.node.item?.let(onOpenItem)
                                        }
                                    }
                                },
                                onLongClick = {
                                    onLaunchIntake(p.node.item?.id, p.node.label)
                                },
                            ),
                    ) {
                        if (isUnreviewed) {
                            val dashColor = MaterialTheme.colorScheme.primary.copy(alpha = 0.65f)
                            Canvas(modifier = Modifier.matchParentSize()) {
                                drawRoundRect(
                                    color = dashColor,
                                    cornerRadius = CornerRadius(12.dp.toPx(), 12.dp.toPx()),
                                    style = Stroke(
                                        width = 1.4.dp.toPx(),
                                        pathEffect = PathEffect.dashPathEffect(floatArrayOf(8f, 6f), 0f),
                                    ),
                                )
                            }
                        } else {
                            Surface(
                                shape = nodeShape,
                                color = androidx.compose.ui.graphics.Color.Transparent,
                                border = BorderStroke(
                                    if (isHighlighted || isCenter) 1.5.dp else 1.dp,
                                    borderColor,
                                ),
                                modifier = Modifier.matchParentSize(),
                            ) {}
                        }
                        Text(
                            text = p.node.label,
                            style = when (p.ring) {
                                0 -> MaterialTheme.typography.labelMedium
                                1 -> MaterialTheme.typography.labelSmall
                                else -> MaterialTheme.typography.labelSmall
                            },
                            fontWeight = if (isCenter || isCluster) FontWeight.SemiBold else FontWeight.Normal,
                            color = contentColor,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 6.dp),
                        )
                    }
                }

                // Subtle step-back / reset chip on canvas
                if (focusedClusterId != null || panOffset != Offset.Zero || abs(zoom - 1f) > 0.05f) {
                    Surface(
                        shape = RoundedCornerShape(999.dp),
                        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.92f),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)),
                        modifier = Modifier
                            .align(Alignment.TopStart)
                            .padding(8.dp)
                            .clip(RoundedCornerShape(999.dp))
                            .clickable {
                                focusedClusterId = null
                                panOffset = Offset.Zero
                                zoom = 1f
                            },
                    ) {
                        Text(
                            text = if (focusedClusterId != null) "← Back to Root" else "Reset view",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                        )
                    }
                }
            }

            // 3. Capped Fuzzy Search Dropdown Overlay (3–5 top results)
            if (searchQuery.isNotBlank()) {
                Surface(
                    shape = RoundedCornerShape(12.dp),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.55f)),
                    shadowElevation = 6.dp,
                    modifier = Modifier
                        .fillMaxWidth()
                        .align(Alignment.TopCenter),
                ) {
                    Column(modifier = Modifier.padding(vertical = 4.dp)) {
                        if (searchResults.isEmpty()) {
                            Text(
                                text = "No matching projects or tasks",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                            )
                        } else {
                            searchResults.forEach { hit ->
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clickable {
                                            searchQuery = ""
                                            if (hit.item != null) {
                                                onOpenItem(hit.item)
                                            } else if (hit.clusterId != null) {
                                                focusedClusterId = hit.clusterId
                                                highlightedNodeId = hit.clusterId
                                                panOffset = Offset.Zero
                                                zoom = 1f
                                            }
                                        }
                                        .padding(horizontal = 14.dp, vertical = 9.dp),
                                ) {
                                    Text(
                                        text = hit.label,
                                        style = MaterialTheme.typography.bodyMedium,
                                        fontWeight = FontWeight.Medium,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = hit.subtitle,
                                        style = MaterialTheme.typography.labelSmall,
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
        }
    }
}

private fun buildMapTree(profile: VaultProfile, items: List<ItemModel>): MapNode {
    val clusters = DomainLens.entries.mapNotNull { lens ->
        val matching = items.filter { it.domainLens == lens }
        if (matching.isEmpty()) return@mapNotNull null
        MapNode(
            id = "cluster-${lens.name}",
            label = humanLensLabel(lens),
            kind = MapNodeKind.CLUSTER,
            clusterLens = lens,
            children = matching.take(4).map { item ->
                MapNode(
                    id = "item-${item.id}",
                    label = item.title,
                    kind = MapNodeKind.ITEM,
                    item = item,
                )
            },
        )
    }
    return MapNode(
        id = "root-${profile.name}",
        label = "${profile.label} Map",
        kind = MapNodeKind.ROOT,
        children = clusters,
    )
}

/**
 * Hard depth cap of 2 rings from `center`:
 * - Ring 0: focused center node
 * - Ring 1: immediate children spaced evenly around a circle
 * - Ring 2: up to 3 subnodes fanned outward from each Ring 1 node
 */
private fun layoutRadialTwoRings(
    center: MapNode,
    cx: Float,
    cy: Float,
    r1: Float,
): List<PlacedNode> {
    val out = mutableListOf<PlacedNode>()
    out.add(PlacedNode(center, cx, cy, null, null, ring = 0))

    val ring1 = center.children
    if (ring1.isEmpty()) return out

    val angleStep = (2.0 * PI) / ring1.size.toDouble()
    val r2 = r1 * 0.78f

    ring1.forEachIndexed { idx, child ->
        val angle = -PI / 2.0 + idx * angleStep
        val x1 = cx + (cos(angle) * r1).toFloat()
        val y1 = cy + (sin(angle) * r1).toFloat()
        out.add(PlacedNode(child, x1, y1, cx, cy, ring = 1))

        val subnodes = child.children.take(3)
        if (subnodes.isNotEmpty()) {
            val spread = 0.65
            val startSub = angle - spread * (subnodes.size - 1) / 2.0
            subnodes.forEachIndexed { sIdx, sub ->
                val subAngle = startSub + sIdx * spread
                val x2 = x1 + (cos(subAngle) * r2).toFloat()
                val y2 = y1 + (sin(subAngle) * r2).toFloat()
                out.add(PlacedNode(sub, x2, y2, x1, y1, ring = 2))
            }
        }
    }
    return out
}

private fun runFuzzySearch(
    query: String,
    root: MapNode,
    items: List<ItemModel>,
    limit: Int,
): List<FuzzySearchResult> {
    val q = query.trim().lowercase()
    if (q.isEmpty()) return emptyList()
    val hits = mutableListOf<FuzzySearchResult>()

    for (cluster in root.children) {
        val score = fuzzyScore(q, cluster.label)
        if (score != null) {
            hits.add(
                FuzzySearchResult(
                    id = cluster.id,
                    label = cluster.label,
                    subtitle = "Focus group · ${cluster.children.size} items",
                    score = score + 10,
                    clusterId = cluster.id,
                    item = null,
                )
            )
        }
    }

    for (item in items) {
        val titleScore = fuzzyScore(q, item.title)
        val bcScore = item.breadcrumb?.let { fuzzyScore(q, it)?.minus(25) }
        val best = listOfNotNull(titleScore, bcScore).maxOrNull()
        if (best != null) {
            hits.add(
                FuzzySearchResult(
                    id = "item-${item.id}",
                    label = item.title,
                    subtitle = "${humanLensLabel(item.domainLens)} · ${item.estMinutes} min",
                    score = best,
                    clusterId = "cluster-${item.domainLens.name}",
                    item = item,
                )
            )
        }
    }

    return hits.sortedByDescending { it.score }.take(limit)
}

private fun fuzzyScore(q: String, candidate: String): Int? {
    val c = candidate.lowercase()
    val idx = c.indexOf(q)
    if (idx >= 0) {
        val boundary = if (idx == 0 || !c[idx - 1].isLetterOrDigit()) 40 else 10
        return 200 + boundary - (c.length - q.length).coerceAtMost(60)
    }
    val qChars = q.filter { !it.isWhitespace() }
    if (qChars.isEmpty()) return null
    var qi = 0
    var score = 0
    for (ci in c.indices) {
        if (qi < qChars.length && c[ci] == qChars[qi]) {
            score += 14
            if (ci == 0 || !c[ci - 1].isLetterOrDigit()) score += 16
            qi++
        }
    }
    if (qi == qChars.length) return score
    if (qChars.length >= 4) {
        val words = c.split(Regex("[^a-z0-9]+"))
        if (words.any { it.length >= 3 && editDistanceLeqOne(qChars, it) }) {
            return 90
        }
    }
    return null
}

private fun editDistanceLeqOne(a: String, b: String): Boolean {
    if (abs(a.length - b.length) > 1) return false
    var i = 0
    var j = 0
    var edits = 0
    while (i < a.length && j < b.length) {
        if (a[i] == b[j]) {
            i++
            j++
        } else {
            edits++
            if (edits > 1) return false
            when {
                a.length > b.length -> i++
                b.length > a.length -> j++
                else -> {
                    i++
                    j++
                }
            }
        }
    }
    if (i < a.length || j < b.length) edits++
    return edits <= 1
}

internal fun humanLensLabel(lens: DomainLens): String = when (lens) {
    DomainLens.MAKER -> "Deep Work"
    DomainLens.MANAGER -> "Admin"
    DomainLens.BET -> "Experiment"
}
