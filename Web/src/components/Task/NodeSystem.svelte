<script lang="ts">
  import { onMount } from 'svelte';
  import type { TodoItem } from '../../lib/types';

  // Node interface
  export interface Node {
    id: string;
    title: string;
    content: string;
    x: number;
    y: number;
    width: number;
    height: number;
    isMain: boolean;
    isSubtask?: boolean;
    color: string;
  }

  // Connection interface
  export interface Connection {
    id: string;
    fromId: string;
    toId: string;
  }

  // Safari 15.6 compatibility detection (broader detection)
  const isSafari15 = typeof navigator !== 'undefined' && 
    /Version\/15\.[0-6]/.test(navigator.userAgent) && 
    /Safari/.test(navigator.userAgent) && 
    !/Chrome/.test(navigator.userAgent) &&
    !/Chromium/.test(navigator.userAgent);
  
  // Also detect older Safari versions that may have similar issues
  const isSafariOld = typeof navigator !== 'undefined' &&
    /Safari/.test(navigator.userAgent) &&
    !/Chrome/.test(navigator.userAgent) &&
    !/Chromium/.test(navigator.userAgent) &&
    /Version\/1[0-5]\./.test(navigator.userAgent);
  
  const needsSafariFix = isSafari15 || isSafariOld;

  let {
    task,
    onSave,
    subtasks = []
  } = $props<{
    task: TodoItem,
    onSave: (updatedTask: TodoItem) => void,
    subtasks?: TodoItem[]
  }>();

  // Load saved node layout or initialize with main node and subtasks
  const savedNodes = task._nodeLayout?.nodes || [];
  const savedConnections = task._nodeLayout?.connections || [];

  // Build main node and subtask nodes if not saved
  function buildInitialNodes() {
    const mainNode = {
      id: 'main-node',
      title: task.title,
      content: task.notes || '',
      x: 0,
      y: 0,
      width: 250,
      height: 150,
      isMain: true,
      color: 'var(--color-primary)'
    };
    // Subtask nodes (uneditable, deletable, content synced to title)
    const subtaskNodes = (subtasks || []).map((sub, idx) => ({
      id: `subtask-node-${sub.id}`,
      title: sub.title,
      content: sub.title,
      x: 60 + idx * 180,
      y: 220,
      width: 180,
      height: 80,
      isMain: false,
      isSubtask: true,
      color: 'var(--color-bg-hover)'
    }));
    return [mainNode, ...subtaskNodes];
  }

  let nodes = $state<Node[]>(
    savedNodes.length > 0
      ? savedNodes
      : buildInitialNodes()
  );

  let connections = $state<Connection[]>(savedConnections);

  // Canvas state
  let canvasScale = $state(0.8);
  let canvasOffsetX = $state(0);
  let canvasOffsetY = $state(0);
  let isPanning = $state(false);
  let panStartPos = $state<{ x: number, y: number } | null>(null);
  let canvasContainerRef: HTMLDivElement | null = null;

  // Node interaction state
  let selectedNodeId = $state<string | null>(null);
  let draggedNodeId = $state<string | null>(null);
  let dragOffset = $state<{ dx: number, dy: number } | null>(null);
  let resizedNodeId = $state<string | null>(null);
  let resizeStartPos = $state<{ x: number, y: number, startWidth: number, startHeight: number } | null>(null);

  // Connection state
  let isConnecting = $state(false);
  let connectionStartId = $state<string | null>(null);
  let connectionMousePos = $state<{ x: number, y: number } | null>(null);

  // UI state
  let showHelp = $state(false);
  let editingNodeId = $state<string | null>(null);
  let isFullscreen = $state(false);
  let fullscreenContainer: HTMLDivElement | null = null;

  // Node colors for visual distinction (using CSS variables for theme support)
  const nodeColors = [
    'var(--color-primary)',
    'var(--color-priority-1)',
    'var(--color-priority-2)',
    'var(--color-priority-3)',
    'var(--color-priority-4)'
  ];

  onMount(() => {
    // Center canvas on main node
    setTimeout(() => {
      const mainNode = nodes.find(n => n.isMain);
      if (mainNode && canvasContainerRef) {
        const container = canvasContainerRef;
        const containerRect = container.getBoundingClientRect();
        canvasOffsetX = (containerRect.width - mainNode.width) / 2;
        canvasOffsetY = (containerRect.height - mainNode.height) / 2;
      }
    }, 100);
    
    // Safari 15.6 compatibility: Force SVG repaint
    if (needsSafariFix) {
      setTimeout(() => {
        const svg = canvasContainerRef?.querySelector('.connections-svg');
        if (svg) {
          // Force reflow/repaint for Safari
          svg.getBoundingClientRect();
          // Trigger visibility toggle to force render
          svg.style.visibility = 'hidden';
          setTimeout(() => {
            svg.style.visibility = 'visible';
          }, 16); // One frame at 60fps
        }
      }, 200);
    }
  });

  // Canvas zoom with mouse wheel - only in empty areas or when node has no overflow
  function handleCanvasWheel(e: WheelEvent) {
    const target = e.target as HTMLElement;
    const nodeElement = target.closest('.node') as HTMLElement;
    
    // If over a node, check if it has overflow content
    if (nodeElement) {
      const contentElement = nodeElement.querySelector('.node-content') as HTMLElement;
      if (contentElement) {
        const hasOverflow = contentElement.scrollHeight > contentElement.clientHeight || 
                           contentElement.scrollWidth > contentElement.clientWidth;
        
        // If node has overflow, let it scroll naturally
        if (hasOverflow) {
          return;
        }
        // If no overflow, allow zoom (don't return, continue to zoom logic)
      }
    }
    
    // Only zoom if in empty area or node has no overflow
    if (e.ctrlKey || e.metaKey || e.deltaY !== 0) {
      e.preventDefault();
      const container = canvasContainerRef;
      if (!container) return;

      const rect = container.getBoundingClientRect();
      const mouseX = e.clientX - rect.left;
      const mouseY = e.clientY - rect.top;

      const zoomFactor = e.deltaY > 0 ? 0.9 : 1.1;
      const newScale = Math.min(Math.max(canvasScale * zoomFactor, 0.1), 5);

      const scaleRatio = newScale / canvasScale;
      canvasOffsetX = mouseX - (mouseX - canvasOffsetX) * scaleRatio;
      canvasOffsetY = mouseY - (mouseY - canvasOffsetY) * scaleRatio;
      canvasScale = newScale;
    }
  }

  // Canvas panning - left click on empty area, middle mouse, right click, or Alt+drag
  function handleCanvasMouseDown(e: MouseEvent) {
    if (isConnecting) return;
    
    const target = e.target as HTMLElement;
    const isOverNode = target.closest('.node');
    
    // Start panning if left click on empty area OR middle mouse OR right click OR Alt+drag
    if ((e.button === 0 && !isOverNode) || e.button === 1 || e.button === 2 || (e.button === 0 && e.altKey)) {
      e.preventDefault();
      isPanning = true;
      panStartPos = { x: e.clientX - canvasOffsetX, y: e.clientY - canvasOffsetY };
      if (canvasContainerRef) {
        canvasContainerRef.classList.add('panning');
      }
    }
  }

  function handleCanvasMouseMove(e: MouseEvent) {
    if (isPanning && panStartPos) {
      canvasOffsetX = e.clientX - panStartPos.x;
      canvasOffsetY = e.clientY - panStartPos.y;
    }

    // Handle node dragging
    if (draggedNodeId && dragOffset) {
      const container = canvasContainerRef;
      if (container) {
        const rect = container.getBoundingClientRect();
        const canvasX = (e.clientX - rect.left - canvasOffsetX) / canvasScale;
        const canvasY = (e.clientY - rect.top - canvasOffsetY) / canvasScale;
        
        const node = nodes.find(n => n.id === draggedNodeId);
        if (node) {
          node.x = canvasX - dragOffset.dx;
          node.y = canvasY - dragOffset.dy;
        }
      }
    }

    // Handle node resizing
    if (resizedNodeId && resizeStartPos) {
      const deltaX = (e.clientX - resizeStartPos.x) / canvasScale;
      const deltaY = (e.clientY - resizeStartPos.y) / canvasScale;
      
      const node = nodes.find(n => n.id === resizedNodeId);
      if (node) {
        node.width = Math.max(150, resizeStartPos.startWidth + deltaX);
        node.height = Math.max(80, resizeStartPos.startHeight + deltaY);
      }
    }

    // Update connection mouse position (store in screen space for SVG)
    if (isConnecting && canvasContainerRef) {
      const rect = canvasContainerRef.getBoundingClientRect();
      // Convert to screen space coordinates (same as SVG coordinate system)
      connectionMousePos = {
        x: e.clientX - rect.left,
        y: e.clientY - rect.top
      };
    }
  }

  function handleCanvasMouseUp(e: MouseEvent) {
    if (isPanning) {
      isPanning = false;
      panStartPos = null;
      if (canvasContainerRef) {
        canvasContainerRef.classList.remove('panning');
      }
    }

    if (draggedNodeId) {
      draggedNodeId = null;
      dragOffset = null;
      saveLayout();
    }

    if (resizedNodeId) {
      resizedNodeId = null;
      resizeStartPos = null;
      saveLayout();
    }

    // Cancel connection if mouseup happens on canvas (not on a socket)
    if (isConnecting) {
      const target = e.target as HTMLElement;
      const isOnSocket = target.closest('.node-socket');
      if (!isOnSocket) {
        cancelConnection();
      }
    }
  }

  function handleCanvasMouseLeave() {
    // Cancel connection when leaving canvas
    if (isConnecting) {
      cancelConnection();
    }
  }

  function handleTouchStart(e: TouchEvent) {
    if (e.touches.length === 2) {
      const dx = e.touches[0].clientX - e.touches[1].clientX;
      const dy = e.touches[0].clientY - e.touches[1].clientY;
      initialPinchDistance = Math.sqrt(dx * dx + dy * dy);
      initialPinchScale = canvasScale;
    }
  }

  function handleTouchMove(e: TouchEvent) {
    if (e.touches.length === 2 && initialPinchDistance > 0) {
      e.preventDefault();
      const dx = e.touches[0].clientX - e.touches[1].clientX;
      const dy = e.touches[0].clientY - e.touches[1].clientY;
      const distance = Math.sqrt(dx * dx + dy * dy);
      const scaleRatio = distance / initialPinchDistance;
      canvasScale = Math.min(Math.max(initialPinchScale * scaleRatio, 0.25), 3);
    }
  }

  function handleTouchEnd() {
    initialPinchDistance = 0;
  }

  function resetCanvasView() {
    canvasScale = 0.8;
    const mainNode = nodes.find(n => n.isMain);
    if (mainNode && canvasContainerRef) {
      const containerRect = canvasContainerRef.getBoundingClientRect();
      canvasOffsetX = (containerRect.width - mainNode.width) / 2;
      canvasOffsetY = (containerRect.height - mainNode.height) / 2;
    } else {
      canvasOffsetX = 0;
      canvasOffsetY = 0;
    }
  }

  // Node dragging
  function startNodeDrag(e: MouseEvent, nodeId: string) {
    if ((e.target as HTMLElement).tagName !== 'INPUT') {
      e.preventDefault();
    }
    e.stopPropagation();
    const node = nodes.find(n => n.id === nodeId);
    if (!node) return;

    draggedNodeId = nodeId;
    const container = canvasContainerRef;
    if (container) {
      const rect = container.getBoundingClientRect();
      const canvasX = (e.clientX - rect.left - canvasOffsetX) / canvasScale;
      const canvasY = (e.clientY - rect.top - canvasOffsetY) / canvasScale;
      dragOffset = {
        dx: canvasX - node.x,
        dy: canvasY - node.y
      };
    }
  }

  // Node resizing
  function startNodeResize(e: MouseEvent, nodeId: string) {
    e.stopPropagation();
    const node = nodes.find(n => n.id === nodeId);
    if (!node) return;

    resizedNodeId = nodeId;
    resizeStartPos = {
      x: e.clientX,
      y: e.clientY,
      startWidth: node.width,
      startHeight: node.height
    };
  }

  // Node selection
  function selectNode(nodeId: string) {
    selectedNodeId = nodeId;
  }

  // Node creation
  function addNode(e?: MouseEvent) {
    let position = { x: 0, y: 0 };
    if (e && canvasContainerRef) {
      const rect = canvasContainerRef.getBoundingClientRect();
      position = {
        x: (e.clientX - rect.left - canvasOffsetX) / canvasScale,
        y: (e.clientY - rect.top - canvasOffsetY) / canvasScale
      };
    } else {
      // Default position near center
      position = {
        x: (-canvasOffsetX + 100) / canvasScale,
        y: (-canvasOffsetY + 100) / canvasScale
      };
    }

    const newNode: Node = {
      id: `node-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`,
      title: 'New Node',
      content: '',
      x: position.x,
      y: position.y,
      width: 220,
      height: 120,
      isMain: false,
      color: nodeColors[Math.floor(Math.random() * nodeColors.length)]
    };

    nodes = [...nodes, newNode];
    saveLayout();
  }

  // Add all existing subtasks as nodes from toolbar, avoiding duplicates
  function addSubtaskNode() {
    if (!subtasks) return;
    const existingSubtaskIds = nodes
      .filter(n => n.isSubtask)
      .map(n => n.id.replace('subtask-node-', ''));
    let added = false;
    subtasks.forEach((sub, idx) => {
      if (!existingSubtaskIds.includes(sub.id)) {
        const position = { x: 60 + idx * 180, y: 220 };
        const newNode: Node = {
          id: `subtask-node-${sub.id}`,
          title: sub.title,
          content: sub.title,
          x: position.x,
          y: position.y,
          width: 180,
          height: 80,
          isMain: false,
          isSubtask: true,
          color: 'var(--color-bg-hover)'
        };
        nodes = [...nodes, newNode];
        added = true;
      }
    });
    if (added) saveLayout();
  }

  // Node deletion
  function deleteNode(nodeId: string) {
    const node = nodes.find(n => n.id === nodeId);
    if (node?.isMain) return; // Cannot delete main node

    nodes = nodes.filter(n => n.id !== nodeId);
    connections = connections.filter(c => c.fromId !== nodeId && c.toId !== nodeId);
    if (selectedNodeId === nodeId) {
      selectedNodeId = null;
    }
    saveLayout();
  }

  // Connection management
  function startConnection(e: MouseEvent, nodeId: string) {
    e.preventDefault();
    e.stopPropagation();
    isConnecting = true;
    connectionStartId = nodeId;
    if (canvasContainerRef) {
      const rect = canvasContainerRef.getBoundingClientRect();
      connectionMousePos = {
        x: (e.clientX - rect.left - canvasOffsetX) / canvasScale,
        y: (e.clientY - rect.top - canvasOffsetY) / canvasScale
      };
    }
  }

  function completeConnection(e: MouseEvent, nodeId: string) {
    e.preventDefault();
    e.stopPropagation();
    if (isConnecting && connectionStartId && connectionStartId !== nodeId) {
      // Check if connection already exists
      const exists = connections.some(
        c => (c.fromId === connectionStartId && c.toId === nodeId) ||
             (c.fromId === nodeId && c.toId === connectionStartId)
      );
      
      if (!exists) {
        connections = [...connections, {
          id: `conn-${Date.now()}`,
          fromId: connectionStartId,
          toId: nodeId
        }];
        saveLayout();
      }
    }
    isConnecting = false;
    connectionStartId = null;
    connectionMousePos = null;
  }

  function cancelConnection() {
    isConnecting = false;
    connectionStartId = null;
    connectionMousePos = null;
  }

  function deleteConnection(connectionId: string) {
    connections = connections.filter(c => c.id !== connectionId);
    saveLayout();
  }

  // Get node output socket position (accounting for canvas transform)
  function getOutputSocketPosition(node: Node): { x: number, y: number } {
    // Node coordinates are in canvas space, need to apply transform
    const transformedX = (node.x * canvasScale) + canvasOffsetX;
    const transformedY = (node.y * canvasScale) + canvasOffsetY;
    const transformedWidth = node.width * canvasScale;
    const transformedHeight = node.height * canvasScale;
    
    return {
      x: transformedX + transformedWidth,
      y: transformedY + (transformedHeight / 2)
    };
  }

  // Get node input socket position (accounting for canvas transform)
  function getInputSocketPosition(node: Node): { x: number, y: number } {
    // Node coordinates are in canvas space, need to apply transform
    const transformedX = (node.x * canvasScale) + canvasOffsetX;
    const transformedY = (node.y * canvasScale) + canvasOffsetY;
    const transformedHeight = node.height * canvasScale;
    
    return {
      x: transformedX,
      y: transformedY + (transformedHeight / 2)
    };
  }

  // Save layout to task
  function saveLayout() {
    const updatedTask: TodoItem = {
      ...task,
      _nodeLayout: {
        nodes: nodes.map(n => ({
          id: n.id,
          title: n.title,
          content: n.content,
          x: n.x,
          y: n.y,
          width: n.width,
          height: n.height,
          isMain: n.isMain,
          color: n.color,
          isSubtask: n.isSubtask || false
        })),
        connections: connections
      },
      updatedAt: new Date()
    };
    onSave(updatedTask);
  }

  // Update main node title when task changes
  $effect(() => {
    const mainNode = nodes.find(n => n.isMain);
    if (mainNode && mainNode.title !== task.title) {
      mainNode.title = task.title;
    }
  });

  // Safari 15.6 compatibility: Force SVG update when connections change
  $effect(() => {
    if (needsSafariFix && connections.length > 0 && canvasContainerRef) {
      setTimeout(() => {
        const svg = canvasContainerRef.querySelector('.connections-svg');
        if (svg) {
          // Force reflow
          svg.getBoundingClientRect();
          // Trigger repaint
          svg.style.opacity = '0.99';
          setTimeout(() => {
            svg.style.opacity = '1';
          }, 16);
        }
      }, 50);
    }
  });

  // Sync subtasks to nodes (called explicitly, not as effect)
  export function syncSubtasksToNodes() {
    if (!subtasks || subtasks.length === 0) return;
    
    // Only auto-sync if at least one SUB node already exists
    const hasSubtaskNode = nodes.some(n => n.isSubtask);
    if (!hasSubtaskNode) return;
    
    // Get existing subtask node IDs
    const existingSubtaskNodeIds = new Set(
      nodes.filter(n => n.isSubtask).map(n => n.id.replace('subtask-node-', ''))
    );
    
    // Find missing subtasks
    const missingSubtasks = subtasks.filter(sub => !existingSubtaskNodeIds.has(sub.id));
    if (missingSubtasks.length === 0) return;
    
    // Calculate position for new nodes
    const existingSubtaskNodes = nodes.filter(n => n.isSubtask);
    const baseY = existingSubtaskNodes.length > 0 
      ? Math.max(...existingSubtaskNodes.map(n => n.y)) + 100 
      : 220;
    const startX = existingSubtaskNodes.length > 0 
      ? Math.max(...existingSubtaskNodes.map(n => n.x)) + 200 
      : 60;
    
    // Add missing subtasks as nodes
    missingSubtasks.forEach((sub, idx) => {
      const newNode: Node = {
        id: `subtask-node-${sub.id}`,
        title: sub.title,
        content: sub.title,
        x: startX + idx * 180,
        y: baseY,
        width: 180,
        height: 80,
        isMain: false,
        isSubtask: true,
        color: 'var(--color-bg-hover)'
      };
      nodes = [...nodes, newNode];
    });
  }

  // Simple markdown parser for rendering
  function parseMarkdown(text: string): string {
      if (!text) return '';
      
      let html = text
          // Escape HTML
          .replace(/&/g, '&amp;')
          .replace(/</g, '&lt;')
          .replace(/>/g, '&gt;')
          // Headings (must be at start of line)
          .replace(/^###### (.+)$/gm, '<span class="md-h6">$1</span>')
          .replace(/^##### (.+)$/gm, '<span class="md-h5">$1</span>')
          .replace(/^#### (.+)$/gm, '<span class="md-h4">$1</span>')
          .replace(/^### (.+)$/gm, '<span class="md-h3">$1</span>')
          .replace(/^## (.+)$/gm, '<span class="md-h2">$1</span>')
          .replace(/^# (.+)$/gm, '<span class="md-h1">$1</span>')
          // Bold (must come before italic)
          .replace(/\*\*(.+?)\*\*/g, '<strong class="md-bold">$1</strong>')
          .replace(/__(.+?)__/g, '<strong class="md-bold">$1</strong>')
          // Italic
          .replace(/\*(.+?)\*/g, '<em class="md-italic">$1</em>')
          .replace(/_(.+?)_/g, '<em class="md-italic">$1</em>')
          // Strikethrough
          .replace(/~~(.+?)~~/g, '<del class="md-strikethrough">$1</del>')
          // Inline code
          .replace(/`(.+?)`/g, '<code class="md-code">$1</code>')
          // Links
          .replace(/\[(.+?)\]\((.+?)\)/g, '<a href="$2" class="md-link" target="_blank" rel="noopener">$1</a>')
          // Images
          .replace(/!\[(.+?)\]\((.+?)\)/g, '<img src="$2" alt="$1" class="md-image" />')
          // Blockquote
          .replace(/^> (.+)$/gm, '<blockquote class="md-blockquote">$1</blockquote>')
          // Unordered lists
          .replace(/^[-*+] (.+)$/gm, '<li class="md-list-item"><span class="md-list-bullet">•</span> $1</li>')
          // Ordered lists
          .replace(/^\d+\. (.+)$/gm, '<li class="md-list-item md-ordered">$1</li>')
          // Horizontal rule
          .replace(/^---$/gm, '<hr class="md-hr" />')
          .replace(/^\*\*\*$/gm, '<hr class="md-hr" />')
          // Line breaks (preserve newlines)
          .replace(/\n/g, '<br class="md-br" />');
      
      return html;
  }

  // Keyboard shortcuts
  function handleKeydown(e: KeyboardEvent) {
    // Delete selected node
    if (e.key === 'Delete' && selectedNodeId) {
      deleteNode(selectedNodeId);
    }

    // Escape to cancel operations or exit fullscreen
    if (e.key === 'Escape') {
      if (isFullscreen) {
        toggleFullscreen();
      } else {
        cancelConnection();
        selectedNodeId = null;
      }
    }

    // Ctrl/Cmd + N to add node
    if ((e.ctrlKey || e.metaKey) && e.key === 'n') {
      e.preventDefault();
      addNode();
    }

    // Ctrl/Cmd + 0 to reset zoom
    if ((e.ctrlKey || e.metaKey) && e.key === '0') {
      e.preventDefault();
      resetCanvasView();
    }

    // F11 or Ctrl/Cmd + Shift + F to toggle fullscreen
    if (e.key === 'F11' || ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === 'f')) {
      e.preventDefault();
      toggleFullscreen();
    }
  }

  // Toggle fullscreen mode
  async function toggleFullscreen() {
    if (!fullscreenContainer) return;

    try {
      if (!isFullscreen) {
        // Enter fullscreen
        if (fullscreenContainer.requestFullscreen) {
          await fullscreenContainer.requestFullscreen();
        }
        isFullscreen = true;
      } else {
        // Exit fullscreen
        if (document.exitFullscreen) {
          await document.exitFullscreen();
        }
        isFullscreen = false;
      }
    } catch (err) {
      console.error('Fullscreen error:', err);
      // Fallback: just toggle CSS class
      isFullscreen = !isFullscreen;
    }
  }

  // Listen for fullscreen change events
  function handleFullscreenChange() {
    if (!document.fullscreenElement) {
      isFullscreen = false;
    }
  }
</script>

<svelte:window
  onkeydown={handleKeydown}
  onmousemove={handleCanvasMouseMove}
  onmouseup={handleCanvasMouseUp}
  onfullscreenchange={handleFullscreenChange}
/>

<div class="node-system-container" bind:this={fullscreenContainer} class:fullscreen={isFullscreen}>
  <!-- Canvas -->
  <div
    class="canvas-container"
    bind:this={canvasContainerRef}
    style="background-position: {canvasOffsetX}px {canvasOffsetY}px; background-size: {50 * canvasScale}px {50 * canvasScale}px;"
    onwheel={handleCanvasWheel}
    onmousedown={handleCanvasMouseDown}
    onmousemove={handleCanvasMouseMove}
    onmouseup={handleCanvasMouseUp}
    onmouseleave={handleCanvasMouseUp}
    ontouchstart={handleTouchStart}
    ontouchmove={handleTouchMove}
    ontouchend={handleTouchEnd}
    onclick={(e) => {
      if (e.target === e.currentTarget) {
        selectedNodeId = null;
        if (isConnecting) cancelConnection();
      }
    }}
  >
    <!-- SVG layer for connections - OUTSIDE transformed container for Safari 15.6 compatibility -->
    <svg
      class="connections-svg"
      class:safari15-fix={needsSafariFix}
      width="100%"
      height="100%"
      style="position: absolute; top: 0; left: 0; pointer-events: none; z-index: 0; overflow: visible;"
      xmlns="http://www.w3.org/2000/svg"
    >
      {#each connections as conn (conn.id)}
        {@const fromNode = nodes.find(n => n.id === conn.fromId)}
        {@const toNode = nodes.find(n => n.id === conn.toId)}
        {#if fromNode && toNode}
          {@const fromPos = getOutputSocketPosition(fromNode)}
          {@const toPos = getInputSocketPosition(toNode)}
          {@const controlOffset = 50 * canvasScale}
          <path
            class="connection-line"
            class:safari15-fix={needsSafariFix}
            d="M {fromPos.x} {fromPos.y} C {fromPos.x + controlOffset} {fromPos.y}, {toPos.x - controlOffset} {toPos.y}, {toPos.x} {toPos.y}"
            onclick={(e) => {
              e.stopPropagation();
              deleteConnection(conn.id);
            }}
            style="pointer-events: stroke;"
          />
        {/if}
      {/each}
      {#if isConnecting && connectionStartId && connectionMousePos}
        {@const startNode = nodes.find(n => n.id === connectionStartId)}
        {#if startNode}
          {@const startPos = getOutputSocketPosition(startNode)}
          {@const controlOffset = 50 * canvasScale}
          <path
            class="connection-line-drawing"
            class:safari15-fix={needsSafariFix}
            d="M {startPos.x} {startPos.y} C {startPos.x + controlOffset} {startPos.y}, {connectionMousePos.x - controlOffset} {connectionMousePos.y}, {connectionMousePos.x} {connectionMousePos.y}"
          />
        {/if}
      {/if}
    </svg>

    <!-- Canvas content with transform - nodes only -->
    <div
      class="canvas-content"
      style="transform: translate({canvasOffsetX}px, {canvasOffsetY}px) scale({canvasScale}); transform-origin: 0 0;"
    >
      <!-- Nodes -->
      {#each nodes as node (node.id)}
        <div
          class="node"
          class:selected={selectedNodeId === node.id}
          class:main={node.isMain}
          style="
            left: {node.x}px;
            top: {node.y}px;
            width: {node.width}px;
            height: {node.height}px;
            border-top: 3px solid {node.isMain ? node.color : 'var(--color-primary)'};
          "
          onclick={(e) => {
            e.stopPropagation();
            selectNode(node.id);
            if (!node.isSubtask) {
              editingNodeId = node.id;
            }
          }}
          onmousedown={(e) => {
            if (e.button === 0) {
              const target = e.target as HTMLElement;
              if (
                !target.closest('.node-socket') &&
                !target.closest('.node-resize-handle') &&
                !target.closest('.node-delete-btn') &&
                !target.closest('textarea')
              ) {
                startNodeDrag(e, node.id);
              }
            }
          }}
        >
          <!-- Main node badge -->
          {#if node.isMain}
            <div class="main-node-badge" style="background: {node.color};">
              Main
            </div>
          {/if}

          <!-- Subtask node badge -->
          {#if node.isSubtask}
            <div class="subtask-node-badge">
              SUB
            </div>
            <button
              class="node-delete-btn"
              onclick={(e) => {
                e.stopPropagation();
                deleteNode(node.id);
              }}
              title="Delete subtask node"
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18"></line>
                <line x1="6" y1="6" x2="18" y2="18"></line>
              </svg>
            </button>
          {/if}

          <!-- Delete button (always visible on non-main, non-subtask nodes) -->
          {#if !node.isMain && !node.isSubtask}
            <button
              class="node-delete-btn"
              onclick={(e) => {
                e.stopPropagation();
                deleteNode(node.id);
              }}
              title="Delete node"
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18"></line>
                <line x1="6" y1="6" x2="18" y2="18"></line>
              </svg>
            </button>
          {/if}

          <!-- Content -->
          <div class="node-content">
            {#if node.isMain}
              <div class="md-render">
                <span class="md-placeholder">{task.title}</span>
              </div>
            {:else if node.isSubtask}
              <div class="md-render">
                <span class="md-placeholder">{node.title}</span>
              </div>
            {:else if editingNodeId === node.id}
              <textarea
                bind:value={node.content}
                placeholder="Node content (markdown supported)..."
                oninput={() => saveLayout()}
                onblur={() => editingNodeId = null}
                autofocus
              ></textarea>
            {:else}
              <div
                class="md-render"
              >
                {#if node.content.trim()}
                  {@html parseMarkdown(node.content)}
                {:else}
                  <span class="md-placeholder">Empty (click to edit)</span>
                {/if}
              </div>
            {/if}
          </div>

          <!-- Input socket (left side) -->
          <div
            class="node-socket input-socket"
            class:active={isConnecting && connectionStartId === node.id}
            onmousedown={(e) => {
              e.preventDefault();
              e.stopPropagation();
              startConnection(e, node.id);
            }}
            onmouseup={(e) => {
              e.preventDefault();
              e.stopPropagation();
              completeConnection(e, node.id);
            }}
            title="Drag to connect or drop connection here"
          ></div>

          <!-- Output socket (right side) -->
          <div
            class="node-socket output-socket"
            class:active={isConnecting && connectionStartId === node.id}
            onmousedown={(e) => {
              e.preventDefault();
              e.stopPropagation();
              startConnection(e, node.id);
            }}
            onmouseup={(e) => {
              e.preventDefault();
              e.stopPropagation();
              completeConnection(e, node.id);
            }}
            title="Drag to connect"
          ></div>

          <!-- Resize handle -->
          <div
            class="node-resize-handle"
            onmousedown={(e) => startNodeResize(e, node.id)}
            title="Drag to resize"
          >
            <svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <line x1="22" y1="22" x2="11" y2="22"></line>
              <line x1="22" y1="22" x2="22" y2="11"></line>
            </svg>
          </div>
        </div>
      {/each}
    </div>
  </div>

  <!-- Toolbar -->
  <div class="node-toolbar">
    <button
      class="toolbar-btn"
      onclick={() => addNode()}
      title="Add node (Ctrl+N)"
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <line x1="12" y1="5" x2="12" y2="19"></line>
        <line x1="5" y1="12" x2="19" y2="12"></line>
      </svg>
    </button>
    <button
      class="toolbar-btn"
      onclick={() => addSubtaskNode()}
      title="Add all subtasks as nodes"
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <rect x="4" y="8" width="16" height="8" rx="2"></rect>
        <line x1="8" y1="12" x2="16" y2="12"></line>
      </svg>
    </button>
    <div class="toolbar-divider"></div>
    <button
      class="toolbar-btn"
      onclick={() => resetCanvasView()}
      title="Reset view (Ctrl+0)"
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <circle cx="11" cy="11" r="8"></circle>
        <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
      </svg>
    </button>
    <div class="toolbar-divider"></div>
    <button
      class="toolbar-btn"
      class:active={isFullscreen}
      onclick={() => toggleFullscreen()}
      title="Toggle fullscreen (F11 or Ctrl+Shift+F)"
    >
      {#if isFullscreen}
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M8 3v3a2 2 0 0 1-2 2H3"></path>
          <path d="M21 8h-3a2 2 0 0 1-2-2V3"></path>
          <path d="M3 16v3a2 2 0 0 0 2 2h3"></path>
          <path d="M16 21h3a2 2 0 0 0 2-2v-3"></path>
          <line x1="9" y1="9" x2="15" y2="15"></line>
          <line x1="15" y1="9" x2="9" y2="15"></line>
        </svg>
      {:else}
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M8 3H5a2 2 0 0 0-2 2v3"></path>
          <path d="M21 8V5a2 2 0 0 0-2-2h-3"></path>
          <path d="M3 16v3a2 2 0 0 0 2 2h3"></path>
          <path d="M16 21h3a2 2 0 0 0 2-2v-3"></path>
        </svg>
      {/if}
    </button>
    <div class="toolbar-divider"></div>
    <button
      class="toolbar-btn"
      class:active={showHelp}
      onclick={() => showHelp = !showHelp}
      title="Show help"
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <circle cx="12" cy="12" r="10"></circle>
        <path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"></path>
        <line x1="12" y1="17" x2="12.01" y2="17"></line>
      </svg>
    </button>
    <div class="zoom-indicator">
      {Math.round(canvasScale * 100)}%
    </div>
  </div>

  <!-- Help tooltip -->
  {#if showHelp}
  <div class="help-tooltip">
    <div class="help-item">
      <kbd>Alt+Drag</kbd> or <kbd>Middle Mouse</kbd> - Pan canvas
    </div>
    <div class="help-item">
      <kbd>Ctrl+Scroll</kbd> - Zoom
    </div>
    <div class="help-item">
      <kbd>Ctrl+N</kbd> - Add node
    </div>
    <div class="help-item">
      <kbd>Delete</kbd> - Delete selected node
    </div>
    <div class="help-item">
      <kbd>F11</kbd> or <kbd>Ctrl+Shift+F</kbd> - Toggle fullscreen
    </div>
    <div class="help-item">
      Drag socket - Create connection
    </div>
  </div>
  {/if}
</div>

<style>
  :global(:root) {
    --node-bg: var(--color-bg-base);
    --node-border: color-mix(in srgb, var(--color-text-primary) 30%, var(--color-border));
    --node-text: var(--color-text-primary);
    --node-text-secondary: var(--color-text-secondary);
    --socket-bg: var(--color-bg-sidebar);
    --socket-hover: var(--color-bg-hover);
    --connection-color: var(--color-border);
    --connection-selected: var(--color-primary);
    --toolbar-bg: var(--color-bg-base);
    --toolbar-border: var(--color-border);
    --modal-backdrop: rgba(0, 0, 0, 0.5);
  }

  .node-system-container {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--color-bg-sidebar);
    transition: all 0.3s ease;
  }

  .node-system-container.fullscreen {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    width: 100vw;
    height: 100vh;
    z-index: 9999;
    background: var(--color-bg-base);
  }

  :global(.node-system-container:fullscreen) {
    width: 100vw;
    height: 100vh;
    max-width: 100vw;
    max-height: 100vh;
  }

  /* Canvas */
  .canvas-container {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    cursor: default;
    background-image: 
      linear-gradient(var(--color-border) 1px, transparent 1px),
      linear-gradient(90deg, var(--color-border) 1px, transparent 1px);
    background-size: 50px 50px;
  }

  .canvas-container:active {
    cursor: grabbing;
  }

  .canvas-container.panning {
    cursor: grabbing;
  }

  .canvas-content {
    position: absolute;
    top: 0;
    left: 0;
    width: 0;
    height: 0;
    transform-origin: 0 0;
    will-change: transform;
    overflow: visible;
  }

  /* Connections SVG - MUST be between background and nodes */
  .connections-svg {
    overflow: visible;
    display: block;
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    z-index: 1;
    pointer-events: none;
  }

  /* Safari 15.6 compatibility: Force SVG rendering with multiple fallbacks */
  .connections-svg.safari15-fix {
    transform: translate3d(0, 0, 0);
    -webkit-transform: translate3d(0, 0, 0);
    backface-visibility: visible;
    -webkit-backface-visibility: visible;
    perspective: 1000px;
    -webkit-perspective: 1000px;
    z-index: 1 !important;
    display: block !important;
    visibility: visible !important;
  }

  .connection-line {
    fill: none;
    stroke: var(--color-primary);
    stroke-width: 6;
    pointer-events: stroke;
    cursor: pointer;
    transition: stroke 0.15s, stroke-width 0.15s, opacity 0.15s;
    stroke-linecap: round;
    opacity: 0.95;
    filter: drop-shadow(0 4px 8px rgba(0, 0, 0, 0.25));
  }

  /* Safari 15.6 compatibility: Use solid stroke instead of drop-shadow */
  .connection-line.safari15-fix {
    filter: none !important;
    -webkit-filter: none !important;
    stroke-opacity: 0.95;
    stroke: var(--color-primary) !important;
    vector-effect: non-scaling-stroke;
    -webkit-vector-effect: non-scaling-stroke;
  }

  .connection-line:hover {
    stroke: var(--color-primary);
    stroke-width: 8;
    opacity: 1;
    filter: drop-shadow(0 6px 12px rgba(0, 0, 0, 0.35));
  }

  /* Safari 15.6 compatibility: Simulate hover with thicker stroke */
  .connection-line.safari15-fix:hover {
    filter: none !important;
    -webkit-filter: none !important;
    stroke-opacity: 1;
    stroke-width: 8 !important;
  }

  .connection-line-drawing {
    fill: none;
    stroke: var(--color-primary);
    stroke-width: 6;
    stroke-dasharray: 8, 4;
    pointer-events: none;
    stroke-linecap: round;
    animation: dashAnimation 1s linear infinite;
    filter: drop-shadow(0 4px 8px rgba(0, 0, 0, 0.25));
  }

  /* Safari 15.6 compatibility: Simplified drawing line */
  .connection-line-drawing.safari15-fix {
    filter: none !important;
    -webkit-filter: none !important;
    stroke-opacity: 0.8;
    stroke: var(--color-primary) !important;
    vector-effect: non-scaling-stroke;
    -webkit-vector-effect: non-scaling-stroke;
  }

  @keyframes dashAnimation {
    to {
      stroke-dashoffset: -12;
    }
  }

  /* Nodes */
  .node {
    position: absolute;
    background: var(--node-bg);
    border: 2px solid var(--node-border);
    border-radius: 8px;
    transition: border-color 0.2s, border-width 0.2s;
    display: flex;
    flex-direction: column;
    overflow: visible;
    z-index: 5;
    cursor: grab;
  }

  .node:active {
    cursor: grabbing;
  }

  .node:hover {
    border-color: var(--color-text-secondary);
  }

  .node.selected {
    border-color: var(--color-primary);
    border-width: 2px;
    z-index: 10;
  }

  .node.main {
    border-width: 2px;
  }

  .main-node-badge {
    position: absolute;
    top: -10px;
    left: 12px;
    background: var(--color-primary);
    color: white;
    font-size: 10px;
    font-weight: bold;
    padding: 3px 8px;
    border-radius: 12px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    z-index: 5;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.3);
  }
  
  .subtask-node-badge {
    position: absolute;
    top: -10px;
    left: 12px;
    background: var(--color-bg-hover);
    color: var(--color-text-primary);
    font-size: 9px;
    font-weight: bold;
    padding: 2px 6px;
    border-radius: 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    z-index: 5;
    border: 1px solid var(--color-border);
  }

  .node-delete-btn {
    position: absolute;
    top: -8px;
    right: -8px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: none;
    background: #dc3545;
    color: white;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: all 0.15s;
    z-index: 25;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.3);
  }

  .node:hover .node-delete-btn {
    opacity: 1;
  }

  /* Node Content */
  .node-content {
    flex: 1;
    padding: 16px 12px 12px 12px;
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--color-border) transparent;
  }

  .node-content::-webkit-scrollbar {
    width: 6px;
  }

  .node-content::-webkit-scrollbar-track {
    background: transparent;
  }

  .node-content::-webkit-scrollbar-thumb {
    background: var(--color-border);
    border-radius: 3px;
  }

  .node-content::-webkit-scrollbar-thumb:hover {
    background: var(--color-text-secondary);
  }

  /* When node is being hovered and has overflow, show scrollbar */
  .node:hover .node-content {
    overflow: auto;
  }

  /* When node has no overflow, hide scrollbar but keep hover capability for panning */
  .node-content.no-overflow {
    overflow: hidden;
  }
  .node-content.no-overflow::-webkit-scrollbar {
    display: none;
  }
  .node-content.no-overflow::-webkit-scrollbar-thumb {
    display: none;
  }

  .node-content textarea {
    width: 100%;
    height: 100%;
    min-height: 80px;
    border: none;
    background: transparent;
    color: var(--node-text);
    font-size: 13px;
    font-family: inherit;
    resize: none;
    line-height: 1.5;
  }

  .node-content textarea:focus {
    outline: none;
  }

  .node-content textarea::placeholder {
    color: var(--node-text-secondary);
  }

  /* Node Sockets */
  .node-socket {
    position: absolute;
    width: 14px;
    height: 14px;
    background: var(--socket-bg);
    border: 2px solid var(--color-primary);
    border-radius: 50%;
    cursor: crosshair;
    pointer-events: auto;
    transition: all 0.15s;
    z-index: 20;
    opacity: 1;
  }

  .node-socket:hover {
    background: var(--socket-hover);
    border-color: var(--color-primary);
    transform: scale(1.3);
    box-shadow: 0 0 8px var(--color-primary);
  }

  .node-socket.active {
    background: var(--color-primary);
    border-color: var(--color-primary);
    transform: scale(1.3);
    box-shadow: 0 0 10px var(--color-primary);
  }

  .input-socket {
    left: -7px;
    top: 50%;
    transform: translateY(-50%);
  }

  .input-socket:hover,
  .input-socket.active {
    transform: translateY(-50%) scale(1.3);
  }

  .output-socket {
    right: -7px;
    top: 50%;
    transform: translateY(-50%);
  }

  .output-socket:hover,
  .output-socket.active {
    transform: translateY(-50%) scale(1.3);
  }

  /* Resize Handle */
  .node-resize-handle {
    position: absolute;
    bottom: 0;
    right: 0;
    width: 20px;
    height: 20px;
    cursor: nwse-resize;
    color: var(--node-text-secondary);
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: opacity 0.15s;
    z-index: 15;
  }

  .node:hover .node-resize-handle,
  .node.selected .node-resize-handle {
    opacity: 1;
  }

  .node-resize-handle:hover {
    color: var(--color-primary);
  }


  /* Toolbar */
  .node-toolbar {
    position: absolute;
    top: 16px;
    right: 16px;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 8px;
    background: var(--toolbar-bg);
    border: 1px solid var(--toolbar-border);
    border-radius: 8px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
    z-index: 100;
  }

  .toolbar-btn {
    width: 24px;
    height: 24px;
    border-radius: 4px;
    border: none;
    background: transparent;
    color: var(--node-text);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.15s;
    font-size: 14px;
  }

  .toolbar-btn:hover {
    background: #333333;
    color: var(--color-primary);
  }

  .toolbar-divider {
    width: 1px;
    height: 16px;
    background: var(--toolbar-border);
    margin: 0 2px;
  }

  .zoom-indicator {
    font-size: 12px;
    font-weight: 600;
    color: var(--node-text-secondary);
    padding: 0 8px;
    min-width: 40px;
    text-align: center;
  }

  /* Add Node Modal */
  .add-node-modal-backdrop {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: var(--modal-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .add-node-modal {
    background: var(--node-bg);
    border: 1px solid var(--node-border);
    border-radius: 12px;
    padding: 24px;
    min-width: 400px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  }

  .add-node-modal h3 {
    margin: 0 0 20px 0;
    font-size: 18px;
    font-weight: 600;
    color: var(--node-text);
  }

  .form-group {
    margin-bottom: 16px;
  }

  .form-group label {
    display: block;
    font-size: 13px;
    font-weight: 600;
    color: var(--node-text-secondary);
    margin-bottom: 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .form-group input,
  .form-group textarea {
    width: 100%;
    padding: 10px 12px;
    border: 1px solid var(--node-border);
    border-radius: 6px;
    background: #1a1a1a;
    color: var(--node-text);
    font-size: 14px;
    font-family: inherit;
  }

  .form-group input:focus,
  .form-group textarea:focus {
    outline: none;
    border-color: var(--color-primary);
  }

  .form-group textarea {
    min-height: 100px;
    resize: vertical;
  }

  .modal-actions {
    display: flex;
    gap: 8px;
    justify-content: flex-end;
    margin-top: 20px;
  }

  .btn {
    padding: 10px 20px;
    border-radius: 6px;
    border: none;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s;
  }

  .btn.primary {
    background: var(--color-primary);
    color: white;
  }

  .btn.primary:hover {
    filter: brightness(0.9);
  }

  .btn.secondary {
    background: #333333;
    color: var(--node-text);
  }

  .btn.secondary:hover {
    background: #404040;
  }

  /* Help Tooltips */
  .help-tooltip {
    position: absolute;
    bottom: 16px;
    left: 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px;
    background: var(--toolbar-bg);
    border: 1px solid var(--toolbar-border);
    border-radius: 8px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
    z-index: 100;
    font-size: 12px;
    color: var(--node-text-secondary);
  }

  .help-item {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  kbd {
    padding: 3px 6px;
    background: #333333;
    border: 1px solid #404040;
    border-radius: 4px;
    font-size: 11px;
    font-family: monospace;
    color: var(--node-text);
  }
  /* Markdown Rendering */
  .md-render {
    width: 100%;
    min-height: 18px;
    padding: 4px;
    font-size: 13px;
    line-height: 1.5;
    color: var(--node-text);
    cursor: text;
  }

  .md-render:hover {
    background: color-mix(in srgb, var(--color-primary) 5%, transparent);
    border-radius: 4px;
  }

  .md-placeholder {
    color: var(--node-text-secondary);
    font-style: italic;
    opacity: 0.6;
  }

  /* Markdown Headings */
  .md-h1 {
    display: block;
    font-size: 2em;
    font-weight: 700;
    line-height: 1.3;
    margin: 0.5em 0;
    color: var(--node-text);
  }

  .md-h2 {
    display: block;
    font-size: 1.5em;
    font-weight: 600;
    line-height: 1.35;
    margin: 0.5em 0;
    color: var(--node-text);
  }

  .md-h3 {
    display: block;
    font-size: 1.25em;
    font-weight: 600;
    line-height: 1.4;
    margin: 0.5em 0;
    color: var(--node-text);
  }

  .md-h4 {
    display: block;
    font-size: 1.1em;
    font-weight: 600;
    line-height: 1.4;
    margin: 0.5em 0;
    color: var(--node-text);
  }

  .md-h5 {
    display: block;
    font-size: 1em;
    font-weight: 600;
    line-height: 1.5;
    margin: 0.5em 0;
    color: var(--node-text-secondary);
  }

  .md-h6 {
    display: block;
    font-size: 0.9em;
    font-weight: 600;
    line-height: 1.5;
    margin: 0.5em 0;
    color: var(--node-text-secondary);
  }

  /* Markdown Text Formatting */
  .md-bold {
    font-weight: 700;
    color: var(--node-text);
  }

  .md-italic {
    font-style: italic;
    color: var(--node-text);
  }

  .md-strikethrough {
    text-decoration: line-through;
    color: var(--node-text-secondary);
  }

  .md-code {
    font-family: var(--font-family-mono, 'SF Mono', Monaco, monospace);
    font-size: 0.9em;
    padding: 2px 6px;
    border-radius: 4px;
    background: var(--color-bg-hover);
    color: var(--color-priority-2);
    border: 1px solid var(--color-border);
  }

  /* Markdown Links */
  .md-link {
    color: var(--color-primary);
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .md-link:hover {
    color: var(--color-primary-dark, var(--color-primary));
    text-decoration: none;
  }

  /* Markdown Images */
  .md-image {
    max-width: 100%;
    height: auto;
    border-radius: 4px;
    margin: 8px 0;
  }

  /* Markdown Blockquote */
  .md-blockquote {
    display: block;
    border-left: 3px solid var(--color-primary);
    padding-left: 12px;
    margin: 8px 0;
    color: var(--node-text-secondary);
    font-style: italic;
    background: color-mix(in srgb, var(--color-primary) 5%, transparent);
    padding: 8px 12px;
    border-radius: 0 4px 4px 0;
  }

  /* Markdown Lists */
  .md-list-item {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 2px 0;
    line-height: 1.5;
  }

  .md-list-bullet {
    color: var(--node-text-secondary);
    font-weight: bold;
    flex-shrink: 0;
  }

  .md-list-item.md-ordered {
    position: relative;
  }

  /* Markdown Horizontal Rule */
  .md-hr {
    border: none;
    border-top: 2px solid var(--node-border);
    margin: 16px 0;
  }

  .md-br {
    display: block;
    content: '';
    margin: 0;
    padding: 0;
  }
</style>
