package app.dolisty.ui

import android.Manifest
import android.location.Geocoder
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.MyLocation
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.dolisty.Places
import app.dolisty.R
import app.dolisty.core.Place
import app.dolisty.core.TaskDetail
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Pick the place a task reminds at. Location access is asked for here, the
 * first time a location reminder is set, and not before.
 */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun PlaceSheet(state: AppState, task: TaskDetail, onClose: () -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val start = task.location
    var name by remember { mutableStateOf(start?.name ?: "") }
    var lat by remember { mutableStateOf(start?.latitude?.toString() ?: "") }
    var lon by remember { mutableStateOf(start?.longitude?.toString() ?: "") }
    var radius by remember { mutableFloatStateOf((start?.radius ?: 150.0).toFloat()) }
    var onLeave by remember { mutableStateOf(start?.onLeave ?: false) }
    var explainBackground by remember { mutableStateOf(false) }
    var pendingLocate by remember { mutableStateOf(false) }
    val recent = remember { state.core.recentPlaces() }
    val noFix = stringResource(R.string.no_location_fix)
    val notFound = stringResource(R.string.address_not_found)
    val denied = stringResource(R.string.location_denied)
    val needAlways = stringResource(R.string.location_need_always)

    fun place(): Place? {
        val la = lat.replace(',', '.').toDoubleOrNull() ?: return null
        val lo = lon.replace(',', '.').toDoubleOrNull() ?: return null
        if (la !in -90.0..90.0 || lo !in -180.0..180.0) return null
        return Place(name.trim(), la, lo, radius.toDouble(), onLeave)
    }

    fun locate() {
        Places.current(context) { loc ->
            if (loc == null) {
                state.toast(noFix)
            } else {
                lat = "%.6f".format(java.util.Locale.ROOT, loc.latitude)
                lon = "%.6f".format(java.util.Locale.ROOT, loc.longitude)
            }
        }
    }

    fun save() {
        val p = place() ?: return
        state.core.setLocation(task.id, p)
        state.changed()
        onClose()
    }

    val askBackground = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        if (!ok) state.toast(needAlways)
        save()
    }
    val askForeground = rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { got ->
        if (got.values.any { it }) {
            if (pendingLocate) {
                pendingLocate = false
                locate()
            } else if (!Places.hasBackground(context)) {
                explainBackground = true
            } else {
                save()
            }
        } else {
            pendingLocate = false
            state.toast(denied)
        }
    }
    val foregroundPermissions = arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION)

    ModalBottomSheet(onDismissRequest = onClose) {
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 20.dp).navigationBarsPadding().imePadding(),
        ) {
            Text(stringResource(R.string.place_title), style = MaterialTheme.typography.titleLarge)
            Spacer(Modifier.height(12.dp))
            SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                SegmentedButton(selected = !onLeave, onClick = { onLeave = false }, shape = SegmentedButtonDefaults.itemShape(0, 2)) {
                    Text(stringResource(R.string.when_arriving))
                }
                SegmentedButton(selected = onLeave, onClick = { onLeave = true }, shape = SegmentedButtonDefaults.itemShape(1, 2)) {
                    Text(stringResource(R.string.when_leaving))
                }
            }
            Spacer(Modifier.height(12.dp))
            OutlinedTextField(
                value = name,
                onValueChange = { name = it },
                label = { Text(stringResource(R.string.place_name)) },
                placeholder = { Text(stringResource(R.string.place_name_hint)) },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            if (recent.isNotEmpty()) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.padding(top = 6.dp)) {
                    for (r in recent) {
                        AssistChip(onClick = {
                            name = r.name
                            lat = r.latitude.toString()
                            lon = r.longitude.toString()
                            radius = r.radius.toFloat()
                        }, label = { Text(r.name.ifBlank { "%.3f, %.3f".format(r.latitude, r.longitude) }) })
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = {
                    if (Places.hasForeground(context)) {
                        locate()
                    } else {
                        pendingLocate = true
                        askForeground.launch(foregroundPermissions)
                    }
                }) {
                    Icon(Icons.Outlined.MyLocation, null)
                    Spacer(Modifier.width(6.dp))
                    Text(stringResource(R.string.use_my_location))
                }
                if (Geocoder.isPresent()) {
                    OutlinedButton(enabled = name.isNotBlank(), onClick = {
                        scope.launch {
                            val hit = withContext(Dispatchers.IO) {
                                runCatching {
                                    @Suppress("DEPRECATION")
                                    Geocoder(context).getFromLocationName(name, 1)?.firstOrNull()
                                }.getOrNull()
                            }
                            if (hit == null) {
                                state.toast(notFound)
                            } else {
                                lat = hit.latitude.toString()
                                lon = hit.longitude.toString()
                            }
                        }
                    }) {
                        Icon(Icons.Outlined.Search, null)
                        Spacer(Modifier.width(6.dp))
                        Text(stringResource(R.string.find_address))
                    }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
                OutlinedTextField(
                    value = lat, onValueChange = { lat = it }, label = { Text(stringResource(R.string.latitude)) },
                    singleLine = true, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), modifier = Modifier.weight(1f),
                )
                OutlinedTextField(
                    value = lon, onValueChange = { lon = it }, label = { Text(stringResource(R.string.longitude)) },
                    singleLine = true, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal), modifier = Modifier.weight(1f),
                )
            }
            Spacer(Modifier.height(8.dp))
            Text(stringResource(R.string.radius, radius.toInt().toString()), style = MaterialTheme.typography.bodyMedium)
            Slider(value = radius, onValueChange = { radius = (it / 25).toInt() * 25f }, valueRange = 100f..1000f)
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(vertical = 12.dp)) {
                Spacer(Modifier.weight(1f))
                TextButton(onClick = onClose) { Text(stringResource(R.string.cancel)) }
                Button(enabled = place() != null, onClick = {
                    when {
                        !Places.hasForeground(context) -> askForeground.launch(foregroundPermissions)
                        !Places.hasBackground(context) -> explainBackground = true
                        else -> save()
                    }
                }) { Text(stringResource(R.string.save)) }
            }
        }
    }

    if (explainBackground) {
        AlertDialog(
            onDismissRequest = { explainBackground = false; save() },
            title = { Text(stringResource(R.string.always_title)) },
            text = { Text(stringResource(R.string.always_explain)) },
            confirmButton = {
                TextButton(onClick = {
                    explainBackground = false
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                        askBackground.launch(Manifest.permission.ACCESS_BACKGROUND_LOCATION)
                    } else {
                        save()
                    }
                }) { Text(stringResource(R.string.continue_)) }
            },
            dismissButton = { TextButton(onClick = { explainBackground = false; save() }) { Text(stringResource(R.string.not_now)) } },
        )
    }
}
