# C frame handoff

A `SprigFrame` owns the commands, fonts, pixel images and effect references needed to reproduce a completed
document update. Record it on the document owner and pass it to the render owner. The render core maintains
its own mirror, rasterizes glyphs and generates the usual buffer/atlas writes and passes. The document can
advance or be freed while the render owner works.

```c
/* Document owner: create these once, then recycle packets after consumers return them. */
SprigFrameRecorder *recorder = sprig_frame_recorder_new();
SprigFrame *frame = sprig_frame_new();
/* After a successful sprig_document_update, checking each status: */
SprigStatus recorded = sprig_document_record_frame(doc, recorder, frame, false);
/* Enqueue frame only after recorded == SPRIG_OK; no further access until it returns. */

/* Render owner: core belongs to this thread. */
SprigStatus applied = sprig_core_apply_frame(core, frame);
/* After applied == SPRIG_OK, use the normal core writes/passes to upload and draw. */
/* Return frame to the producer, or sprig_frame_free(frame). */
```

The [complete C99 example](../examples/c/frames.c) frees its document and recorder, then consumes the owned
packets on a native Windows/POSIX render thread. It checks sequence errors, incremental color patches, owned
fonts/images and recovery after deliberately dropping a packet. CI runs it as C99 and C23 and checks C++11.

Each recorder defines an independent stream and tracks the fonts it has sent. Multiple recorders can capture
the same document for independent renderers. A frame handle holds one packet; overwriting it reuses storage.
A bounded queue with two or three recycled handles lets document and renderer advance independently without
unbounded retained frames. The host supplies that queue and synchronization; Sprig starts no page/render thread.
A packet can be read by several consumers concurrently, but overwrite/free requires all readers to finish.

Every capture gets a new sequence, including clock-only packets. Apply incremental packets in order, with
none skipped. Duplicate, older and out-of-order packets report `SPRIG_ERROR_STATE` before changing the core;
the core remains usable. A gap can be repaired by applying missing packets, or by capturing with `full=true`
and applying the newer full snapshot. A full snapshot can initialize any core or switch its stream. A full
packet older than the last applied packet in that same stream is still rejected.

The first capture, a new document (including reload), a scale change, or skipped document updates automatically
records a full snapshot. Capturing the same update again records only the clock unless full is requested.
Capturing does not call update. Mutations not yet updated are not a new frame. `sprig_frame_info` identifies the
stream, capture sequence, document update, target dimensions, scale and damage type. Reading an unrecorded or
poisoned packet fails. Recorders and packets can be freed independently of one another and their documents.

`sprig_core_update` is still useful when document and rendering share an owner. Switching back to that direct
path discards the core's stream mirror; resuming packet consumption requires a full snapshot. Budget changes
or a glyph-cache reset rebuild from the retained mirror even if the next packet only advances the clock.
An explicit `sprig_core_set_view` remains in effect; otherwise each packet supplies the target size.

Packet ownership ends at Sprig's data. Native texture keys and canvas node IDs identify host-owned resources,
which must remain valid until the GPU finishes using them. Effect registrations stay alive through packet/core
references; callbacks can run on the render owner under the existing concurrent callback contract. Core getters
still return borrowed pointers: copy upload bytes before the next core mutation. Applying a packet does not
submit GPU work, and freeing one is not a GPU fence.
