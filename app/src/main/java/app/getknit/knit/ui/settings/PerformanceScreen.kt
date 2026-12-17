package app.getknit.knit.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.getknit.knit.R
import app.getknit.knit.ui.components.BarTitle
import coil3.imageLoader
import java.util.Locale

/** Settings › Performance: a small image cache by default, with a manual way to release its current bitmaps. */
@Composable
fun PerformanceScreen(onBack: () -> Unit) {
    val context = LocalContext.current
    var refresh by remember { mutableIntStateOf(0) }
    var cleared by remember { mutableIntStateOf(0) }
    val heap = remember(refresh) {
        val runtime = Runtime.getRuntime()
        val usedBytes = runtime.totalMemory() - runtime.freeMemory()
        val used = usedBytes / (1024.0 * 1024.0)
        val available = (runtime.maxMemory() - usedBytes) / (1024.0 * 1024.0)
        String.format(Locale.getDefault(), "%.1f", used) to
            String.format(Locale.getDefault(), "%.1f", available)
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { BarTitle(stringResource(R.string.performance_title)) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = stringResource(R.string.action_back))
                    }
                },
            )
        },
    ) { padding ->
        Column(
            modifier = Modifier.fillMaxSize().padding(padding).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(stringResource(R.string.performance_intro), style = MaterialTheme.typography.bodyMedium)
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(stringResource(R.string.performance_heap_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.performance_heap_value, heap.first, heap.second))
                    Text(
                        stringResource(R.string.performance_heap_note),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(stringResource(R.string.performance_clear_title), style = MaterialTheme.typography.titleMedium)
                    Text(stringResource(R.string.performance_clear_subtitle), style = MaterialTheme.typography.bodyMedium)
                    Button(
                        onClick = {
                            context.imageLoader.memoryCache?.clear()
                            cleared++
                            refresh++
                        },
                    ) {
                        Text(stringResource(R.string.performance_clear_button))
                    }
                    if (cleared > 0) {
                        Text(stringResource(R.string.performance_cleared), color = MaterialTheme.colorScheme.primary)
                    }
                }
            }
        }
    }
}
