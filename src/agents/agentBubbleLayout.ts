import { MIN_BUBBLE_STAGE_W_LOG, agentBubbleEl, agentCompanion, cat3d, clearTransientStageLocks, currentPeekEdge, isTauriRuntime, petStageEl, reminderBubble, reminderBubbleEl, settings } from '../main';
import type { BubbleHeadroomInsets, BubbleHeadroomRequest } from '../main';
import { invoke } from '@tauri-apps/api/core';
import { syncSceneButton } from '../cat3d/sceneButton';

interface AgentBubbleAnchorInput {
  stageHeight: number;
  peekEdge: 'none' | 'left' | 'right';
  keyboardLayout: string;
  /** K61: how far the worn hat rises above the ears, a fraction of the stage height. */
  hatLift: number;
}

interface AgentBubbleAnchorResult {
  /** Desired CSS `bottom` distance from the window bottom edge so the lowest bubble hugs right above the cat. */
  desiredBottomPx: number;
  /** Space already available inside the un-extended pet stage above the bottom-most bubble anchor. */
  builtInHeadroomPx: number;
}

/**
 * Computes the vertical bottom-anchor for the upward-stacking agent bubble container.
 * - Normal seated mode: clears the ears' top contour closely without covering the pet.
 * - Edge-peek mode (`left` / `right`): drops right onto the peeking head's upper contour (`ry ≈ 0.30–0.34`)
 *   so status pills hug the peeking pet instead of floating far away at the top center.
 */
function computeAgentBubbleAnchor(input: AgentBubbleAnchorInput): AgentBubbleAnchorResult {
  const stageH = Math.max(1, input.stageHeight);
  const topMargin = 6;
  const gapAbovePet = Math.max(4, Math.min(7, Math.round(stageH * 0.014)));
  const layout = input.keyboardLayout;

  let headTopFrac: number;
  if (input.peekEdge === 'left' || input.peekEdge === 'right') {
    headTopFrac = 0.275;
  } else {
    if (layout === '108') headTopFrac = 0.145;
    else if (layout === 'tkl') headTopFrac = 0.164; // the old 98 window size
    else headTopFrac = 0.186;
    headTopFrac -= input.hatLift;
  }

  const anchorTopPx = Math.max(topMargin, Math.round(stageH * headTopFrac) - gapAbovePet);
  return {
    desiredBottomPx: Math.max(0, Math.round(stageH - anchorTopPx)),
    builtInHeadroomPx: Math.max(0, anchorTopPx - topMargin),
  };
}

export let appliedBubbleHeadroomLog = 0;

export let appliedBubbleLeftLog = 0;

export let appliedBubbleRightLog = 0;

export let bubbleHeadroomEpoch = 0;

export let lastBubbleReqTop = 0;

export let lastBubbleReqHoriz = 0;

export let bubbleHeadroomInFlight = false;

export let bubbleHeadroomQueuedReq: BubbleHeadroomRequest | null = null;

/**
 * K57: the reminder bubble's tail ends this far down the stage, a little above the 3D cat's head (measured on the 65,
 * tkl and 108 windows; the agents' anchor is a 2D-era guess that sits higher, and by a different amount per layout).
 * K58: 0.25 sat on the ears; the user asked for a little more room.
 */
const REMINDER_HEAD_FRAC = 0.23;
/** K57: room between the reminder bubble and the agent stack for its float, click swell and wobbly line. */
const REMINDER_GAP_PX = 12;

export let bubbleHeadroomShrinkTimer: number | null = null;

export let bubbleLayoutRafId: number | null = null;

export function resetBubbleHeadroomCss(nextEpoch?: number): void {
  if (typeof nextEpoch === 'number' && Number.isFinite(nextEpoch) && nextEpoch > bubbleHeadroomEpoch) {
    bubbleHeadroomEpoch = nextEpoch;
  } else {
    bubbleHeadroomEpoch += 1;
  }
  appliedBubbleHeadroomLog = 0;
  appliedBubbleLeftLog = 0;
  appliedBubbleRightLog = 0;
  lastBubbleReqTop = 0;
  lastBubbleReqHoriz = 0;
  bubbleHeadroomQueuedReq = null;
  if (bubbleHeadroomShrinkTimer !== null) {
    window.clearTimeout(bubbleHeadroomShrinkTimer);
    bubbleHeadroomShrinkTimer = null;
  }
  document.documentElement.style.setProperty('--bubble-headroom', '0px');
  document.documentElement.style.removeProperty('--bubble-pad-left');
  document.documentElement.style.removeProperty('--bubble-pad-right');
  clearTransientStageLocks();
}

export function getPetStageHeight(): number {
  const insetDerived = Math.max(1, Math.round(window.innerHeight - appliedBubbleHeadroomLog));
  const raw = petStageEl?.clientHeight ? Math.min(petStageEl.clientHeight, window.innerHeight) : insetDerived;
  return Math.max(1, raw);
}

export function getPetStageWidth(): number {
  const insetDerived = Math.max(
    1,
    Math.round(window.innerWidth - appliedBubbleLeftLog - appliedBubbleRightLog),
  );
  const raw = petStageEl?.clientWidth ? Math.min(petStageEl.clientWidth, window.innerWidth) : insetDerived;
  return Math.max(1, raw);
}

export function applyAgentBubbleStackPosition(): {
  neededHeadroomLog: number;
  neededHorizLog: number;
  visible: boolean;
} {
  if (!agentBubbleEl) return { neededHeadroomLog: 0, neededHorizLog: 0, visible: false };
  const peek = currentPeekEdge;
  agentBubbleEl.dataset.peek = peek;

  const stageH = getPetStageHeight();
  const stageW = getPetStageWidth();
  const hatLift = cat3d?.hatLift ?? 0;
  const anchor = computeAgentBubbleAnchor({
    stageHeight: stageH,
    peekEdge: peek,
    keyboardLayout: settings.keyboardLayout,
    hatLift,
  });

  const agentsVisible =
    !agentBubbleEl.classList.contains('hidden') && agentCompanion.getActiveSessionCount() > 0;
  // K57: the reminder bubble sits on the head, below the agents' anchor, and lifts the agent stack clear of it.
  if (reminderBubbleEl) reminderBubbleEl.dataset.peek = peek;
  const reminderEl = reminderBubble.occupiesSpace() ? reminderBubbleEl : null;
  const reminderDrop =
    reminderEl && peek === 'none' ? anchor.desiredBottomPx - Math.round(stageH * (1 - REMINDER_HEAD_FRAC + hatLift)) : 0;
  const reminderLift = reminderEl ? Math.max(0, reminderEl.offsetHeight + REMINDER_GAP_PX - reminderDrop) : 0;
  const visible = agentsVisible || reminderEl !== null;
  const stackH = (agentsVisible ? agentBubbleEl.offsetHeight : 0) + reminderLift;
  const topMargin = 6;
  const neededHeadroomLog = visible
    ? Math.max(0, Math.ceil(stackH - anchor.builtInHeadroomPx))
    : 0;
  const handoverActive = Boolean(document.documentElement.style.getPropertyValue('--pet-stage-w'));
  const neededHorizLog =
    visible && !handoverActive
      ? Math.max(0, Math.ceil(MIN_BUBBLE_STAGE_W_LOG - stageW))
      : 0;

  // Clamp bottom against the actual window height so even when parked at the top bezel of the
  // monitor (where native headroom expansion clamps to work_area.top), the top pill never clips.
  const effectiveWinH = Math.max(stageH, window.innerHeight, stageH + appliedBubbleHeadroomLog);
  const maxSafeBottom = Math.max(0, Math.floor(effectiveWinH - stackH - topMargin));
  const finalBottom = visible
    ? Math.min(anchor.desiredBottomPx, maxSafeBottom)
    : anchor.desiredBottomPx;
  agentBubbleEl.style.setProperty('--agent-bubble-bottom', `${finalBottom + reminderLift}px`);
  reminderBubbleEl?.style.setProperty('--reminder-bubble-bottom', `${finalBottom - reminderDrop}px`);
  reminderBubble.syncRect();
  syncSceneButton();

  return { neededHeadroomLog, neededHorizLog, visible };
}

export function flushBubbleHeadroomRequest(req: BubbleHeadroomRequest): void {
  if (!isTauriRuntime) return;
  const targetTop = Math.max(0, Math.round(req.top));
  const targetHoriz = Math.max(0, Math.round(req.horiz));
  const curTop = Math.round(appliedBubbleHeadroomLog);
  const curHoriz = Math.round(appliedBubbleLeftLog + appliedBubbleRightLog);
  if (
    !bubbleHeadroomInFlight &&
    ((targetTop === curTop && targetHoriz === curHoriz) ||
      (targetTop === lastBubbleReqTop && targetHoriz === lastBubbleReqHoriz))
  ) {
    return;
  }
  if (bubbleHeadroomInFlight) {
    bubbleHeadroomQueuedReq = { top: targetTop, horiz: targetHoriz };
    return;
  }

  // Temporarily lock `#pet-stage` dimensions ONLY for the in-flight frame while native expansion
  // or collapse runs, then release immediately once resolved so `.pet-stage` stays driven by
  // reactive `calc(100vw - left - right)` / `calc(100vh - top)` and never flickers (#177).
  // Any top change, not only to or from 0: between the window resize and the new `--bubble-headroom` below, the
  // old headroom would squeeze or stretch the stage and the cat would flash for a frame.
  if (targetTop !== curTop) {
    const baseStageH = Math.max(1, Math.round(getPetStageHeight()));
    document.documentElement.style.setProperty('--pet-stage-h', `${baseStageH}px`);
  }
  const hasHorizApplied = appliedBubbleLeftLog > 0 || appliedBubbleRightLog > 0;
  if (targetHoriz > 0 && !hasHorizApplied) {
    const baseStageW = Math.max(1, Math.round(window.innerWidth));
    document.documentElement.style.setProperty('--bubble-stage-w', `${baseStageW}px`);
    document.documentElement.style.setProperty(
      '--bubble-pad-left',
      `calc((100vw - ${baseStageW}px) * 0.5)`,
    );
  } else if (targetHoriz === 0 && hasHorizApplied) {
    const baseStageW = Math.max(1, Math.round(getPetStageWidth()));
    document.documentElement.style.setProperty('--bubble-stage-w', `${baseStageW}px`);
    if (appliedBubbleLeftLog <= 0.5) {
      document.documentElement.style.setProperty('--bubble-pad-left', '0px');
    } else if (appliedBubbleRightLog <= 0.5) {
      document.documentElement.style.setProperty(
        '--bubble-pad-left',
        `calc(100vw - ${baseStageW}px)`,
      );
    } else {
      document.documentElement.style.setProperty(
        '--bubble-pad-left',
        `calc((100vw - ${baseStageW}px) * 0.5)`,
      );
    }
  }

  const reqEpoch = bubbleHeadroomEpoch;
  lastBubbleReqTop = targetTop;
  lastBubbleReqHoriz = targetHoriz;
  bubbleHeadroomInFlight = true;
  void invoke<BubbleHeadroomInsets | number>('set_agent_bubble_headroom', {
    requestedLog: targetTop,
    requestedHorizLog: targetHoriz,
    expectedEpoch: reqEpoch,
  })
    .then((raw) => {
      if (reqEpoch !== bubbleHeadroomEpoch) {
        clearTransientStageLocks();
        return;
      }
      if (typeof raw !== 'number' && raw?.stale) {
        if (typeof raw.epoch === 'number' && raw.epoch > bubbleHeadroomEpoch) {
          bubbleHeadroomEpoch = raw.epoch;
        }
        clearTransientStageLocks();
        // Not applied (refused mid-drag, or an old epoch): forget it, else the layout after the drag skips it as
        // already asked and the bubbles sit on the cat until the next event. The drag's end lays out again, so no
        // retry every frame while it lasts.
        lastBubbleReqTop = -1;
        lastBubbleReqHoriz = -1;
        if (!document.querySelector('.pet-dragging')) scheduleAgentBubbleLayout();
        return;
      }
      const parsed: BubbleHeadroomInsets =
        typeof raw === 'number'
          ? { top: Number.isFinite(raw) && raw > 0 ? raw : 0, left: 0, right: 0 }
          : {
              top: Number.isFinite(raw?.top) && raw.top > 0 ? raw.top : 0,
              left: Number.isFinite(raw?.left) && raw.left > 0 ? raw.left : 0,
              right: Number.isFinite(raw?.right) && raw.right > 0 ? raw.right : 0,
              epoch: raw?.epoch,
            };
      if (typeof parsed.epoch === 'number' && parsed.epoch > bubbleHeadroomEpoch) {
        bubbleHeadroomEpoch = parsed.epoch;
      }
      const prevHoriz = appliedBubbleLeftLog + appliedBubbleRightLog;
      appliedBubbleHeadroomLog = parsed.top;
      appliedBubbleLeftLog = parsed.left;
      appliedBubbleRightLog = parsed.right;

      document.documentElement.style.setProperty('--bubble-headroom', `${parsed.top}px`);
      if (parsed.left > 0 || parsed.right > 0) {
        document.documentElement.style.setProperty('--bubble-pad-left', `${parsed.left}px`);
        document.documentElement.style.setProperty('--bubble-pad-right', `${parsed.right}px`);
      } else {
        document.documentElement.style.removeProperty('--bubble-pad-left');
        document.documentElement.style.removeProperty('--bubble-pad-right');
      }
      // Always release temporary px locks so `.pet-stage` tracks real viewport dimensions
      // via `calc(100vw - left - right)` / `calc(100vh - top)`.
      clearTransientStageLocks();
      applyAgentBubbleStackPosition();
      if (Math.abs(parsed.left + parsed.right - prevHoriz) > 0.5) {
        scheduleAgentBubbleLayout();
      }
    })
    .catch(() => {
      clearTransientStageLocks();
      if (appliedBubbleLeftLog <= 0 && appliedBubbleRightLog <= 0) {
        document.documentElement.style.removeProperty('--bubble-pad-left');
        document.documentElement.style.removeProperty('--bubble-pad-right');
      }
    })
    .finally(() => {
      bubbleHeadroomInFlight = false;
      const queued = bubbleHeadroomQueuedReq;
      bubbleHeadroomQueuedReq = null;
      if (
        queued !== null &&
        reqEpoch === bubbleHeadroomEpoch &&
        (queued.top !== Math.round(appliedBubbleHeadroomLog) ||
          queued.horiz !== Math.round(appliedBubbleLeftLog + appliedBubbleRightLog))
      ) {
        flushBubbleHeadroomRequest(queued);
      }
    });
}

export function syncAgentBubbleLayout(): void {
  const { neededHeadroomLog, neededHorizLog } = applyAgentBubbleStackPosition();
  const currentTop = Math.round(appliedBubbleHeadroomLog);
  const currentHoriz = Math.round(appliedBubbleLeftLog + appliedBubbleRightLog);
  const needsGrow = neededHeadroomLog > currentTop || neededHorizLog > currentHoriz;
  const needsShrink = neededHeadroomLog < currentTop || neededHorizLog < currentHoriz;

  if (needsGrow) {
    if (bubbleHeadroomShrinkTimer !== null) {
      window.clearTimeout(bubbleHeadroomShrinkTimer);
      bubbleHeadroomShrinkTimer = null;
    }
    flushBubbleHeadroomRequest({
      top: Math.max(neededHeadroomLog, currentTop),
      horiz: Math.max(neededHorizLog, currentHoriz),
    });
  } else if (needsShrink) {
    // Delay shrinking past the 180ms `.leaving` fade-out so rapid session churn never bounces.
    if (bubbleHeadroomShrinkTimer !== null) {
      window.clearTimeout(bubbleHeadroomShrinkTimer);
    }
    bubbleHeadroomShrinkTimer = window.setTimeout(() => {
      bubbleHeadroomShrinkTimer = null;
      const latest = applyAgentBubbleStackPosition();
      const curT = Math.round(appliedBubbleHeadroomLog);
      const curH = Math.round(appliedBubbleLeftLog + appliedBubbleRightLog);
      if (latest.neededHeadroomLog !== curT || latest.neededHorizLog !== curH) {
        flushBubbleHeadroomRequest({
          top: latest.neededHeadroomLog,
          horiz: latest.neededHorizLog,
        });
      }
    }, 260);
  } else if (bubbleHeadroomShrinkTimer !== null) {
    window.clearTimeout(bubbleHeadroomShrinkTimer);
    bubbleHeadroomShrinkTimer = null;
  }
}

export function scheduleAgentBubbleLayout(immediate = false): void {
  if (immediate) {
    if (bubbleLayoutRafId !== null) {
      cancelAnimationFrame(bubbleLayoutRafId);
      bubbleLayoutRafId = null;
    }
    syncAgentBubbleLayout();
    return;
  }
  if (bubbleLayoutRafId !== null) return;
  bubbleLayoutRafId = requestAnimationFrame(() => {
    bubbleLayoutRafId = null;
    syncAgentBubbleLayout();
  });
}
