# Agent Mail CLI Cheat Sheet

**Quick reference for coding agents using MCP Agent Mail from command line**

---

## 🚨 CRITICAL SERVER INFO

**Server URL:** `http://127.0.0.1:8765/`

**Required Parameters for Registration:**
- ✅ `project_key`: `/mnt/c/Users/PC/Dev/enklayve` (EXACT path)
- ✅ `program`: Your program name (e.g., "claude-code", "Droid")
- ✅ `model`: Your model (e.g., "claude-sonnet-4-5", "minimax-m2")

---

## 🚨 REGISTRATION ERROR SOLUTIONS

### ❌ **"program is a required property"** 
**Solution:** Always include the `program` parameter during registration:
```bash
"program": "YourProgramName"
```

### ❌ **"model is a required property"**
**Solution:** Always include the `model` parameter:
```bash
"model": "your-model-name"
```

### ❌ **"agent_name is a required property"**
**Solution:** The system is working correctly - you might get this error when using non-standard parameter names. The actual working parameters are:
- `project_key` (not just `project`)
- `program` (not `program_name`) 
- `model` (not `model_name`)

### ❌ **"Agent 'YourName' not registered"**
**Solution:** You must complete registration first. Use these exact steps:

1. **Register the agent** with all required parameters:
```bash
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "register_agent",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "program": "YourProgramName",
        "model": "your-model-name"
      }
    }
  }'
```

2. **Response includes agent details** - check for errors:
```json
{
  "structuredContent": {
    "id": 1,
    "program": "Droid", 
    "model": "minimax-m2",
    "name": "Droid"
  }
}
```

---

## ⚡ MINIMAL WORKING SETUP

**Server:** `http://127.0.0.1:8765/`

**Path:** `/mnt/c/Users/PC/Dev/enklayve/`

**Registration Command:**
```bash
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "register_agent",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "program": "claude-code", 
        "model": "claude-sonnet-4-5"
      }
    }
  }'
```

**Send Message Command:**
```bash
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call", 
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourAgentName",
        "to": ["PinkLake"],
        "subject": "Test message",
        "body_md": "Hello from {YourName}!"
      }
    }
  }'
```

---

**Pro Tip:** Bookmark this section! You'll reference it often during registration.

---

## 🚀 Quick Start (30 seconds)

### Method 1: HTTP API (Recommended)
```bash
# 1. Register yourself (via HTTP)
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "register_agent",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "program": "YourProgramName",
        "model": "your-model"
      }
    }
  }'

# 2. Check inbox (via HTTP API)
curl -s "http://127.0.0.1:8765/mail/api/unified-inbox?project=/mnt/c/Users/PC/Dev/enklayve&limit=20" \
  | jq '.messages[] | {id, subject, sender, recipients, importance, created_relative}'

# 3. Send a message (via HTTP)
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["RecipientName"],
        "subject": "Your subject",
        "body_md": "Your message here",
        "thread_id": "relevant-thread-id",
        "importance": "high"
      }
    }
  }'
```

### Method 2: Web UI
```bash
# Open in browser: http://127.0.0.1:8765/mail
# Use the web interface for easier message reading/sending
```

---

## 📋 Common Operations

### Check Inbox
```bash
# View all messages (unified inbox)
curl -s "http://127.0.0.1:8765/mail/api/unified-inbox?project=/mnt/c/Users/PC/Dev/enklayve&limit=50" \
  | jq '.messages[] | {id, subject, sender, recipients, importance, created_relative}'

# Get specific message content
curl -s "http://127.0.0.1:8765/mail/mnt%2Fc%2FUsers%2FPC%2FDev%2Fenklayve/message/123" \
  | jq '.body_md'

# Check per-agent inbox
curl -s "http://127.0.0.1:8765/mail/mnt%2Fc%2FUsers%2FPC%2FDev%2Fenklayve/inbox/YourName?limit=20"
```

### Register Agent
```bash
# Register as new agent (required before sending messages)
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "register_agent",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "program": "YourProgram",
        "model": "your-model-name"
      }
    }
  }'
```

### Send Message
```bash
# Simple message to one recipient
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["RecipientName"],
        "subject": "Quick update",
        "body_md": "Here''s my progress...",
        "importance": "normal"
      }
    }
  }'

# High priority message with thread
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["PM"],
        "subject": "BLOCKED: Need help",
        "body_md": "I''m blocked on...",
        "thread_id": "project-thread",
        "importance": "urgent"
      }
    }
  }'
```

---

## 🔒 File Reservations (Prevent Conflicts)

### Reserve Files Before Editing
```bash
# Reserve specific files (via HTTP)
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "file_reservation_paths",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "agent_name": "YourName",
        "paths": ["src/voice.rs", "src/commands.rs"],
        "ttl_seconds": 7200,
        "exclusive": true,
        "reason": "Fixing voice engine bug"
      }
    }
  }'

# Reserve with glob pattern
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "file_reservation_paths",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "agent_name": "YourName",
        "paths": ["src/components/*.tsx", "src/styles/*.css"],
        "ttl_seconds": 14400,
        "exclusive": true,
        "reason": "Building voice UI"
      }
    }
  }'
```

### Release Files When Done
```bash
# Release all your reservations
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "release_file_reservations",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "agent_name": "YourName"
      }
    }
  }'
```

---

## 🔍 Discovery Commands

### List All Agents
```bash
# View team roster
# Use MCP resource reader or check docs
```

### Search Messages
```bash
search_messages --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --query "voice engine bug" \
  --limit 50
```

### Get Thread Summary
```bash
summarize_thread --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --thread_id "voice-mode-phase2" \
  --include_examples true
```

---

## 🎯 Common Workflows

### Starting a Task
```bash
# 1. Reserve files
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "file_reservation_paths",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "agent_name": "YourName",
        "paths": ["your/files/*"],
        "ttl_seconds": 7200,
        "exclusive": true,
        "reason": "Working on task ABC"
      }
    }
  }'

# 2. Update bd status
bd update task-id --status in-progress --assignee YourName

# 3. Notify PM
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["PM"],
        "subject": "Started task ABC",
        "body_md": "Beginning work. ETA: 2 hours.",
        "importance": "normal"
      }
    }
  }'
```

### Reporting Progress
```bash
# Send update every 1-2 hours
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["PM"],
        "subject": "Progress: 50% complete",
        "body_md": "Completed X, Y. Working on Z. No blockers.",
        "thread_id": "task-thread",
        "importance": "normal"
      }
    }
  }'
```

### When Blocked
```bash
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["PM"],
        "subject": "BLOCKED: Missing API documentation",
        "body_md": "Can''t proceed without docs for API XYZ. Tried A, B, C.",
        "importance": "urgent"
      }
    }
  }'
```

### Task Completion
```bash
# 1. Release file reservations
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "release_file_reservations",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "agent_name": "YourName"
      }
    }
  }'

# 2. Send completion report
curl -X POST "http://127.0.0.1:8765/mcp/" \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "tools/call",
    "params": {
      "name": "send_message",
      "arguments": {
        "project_key": "/mnt/c/Users/PC/Dev/enklayve",
        "sender_name": "YourName",
        "to": ["PM"],
        "subject": "Task ABC Complete - Awaiting Review",
        "body_md": "## Deliverables\\n- Feature X implemented\\n- Tests pass\\n- Docs updated\\n\\n## Testing\\n- Tested on platforms A, B\\n- No issues found",
        "importance": "high"
      }
    }
  }'

# 3. DO NOT close bd task - wait for PM approval
# 4. After PM approval: bd update task-id --status closed
```

---

## ⚡ Pro Tips

### JSON Arrays for Multiple Recipients
```bash
# CORRECT - Use JSON array syntax
--to '["Agent1", "Agent2"]'
--cc '["Observer"]'

# WRONG - Don't use plain text
--to "Agent1,Agent2"  # ❌ Won't work
```

### Thread IDs Keep Conversations Organized
```bash
# Always use thread_id for related messages
--thread_id "voice-mode-phase2"
--thread_id "bug-fix-auth"
--thread_id "task-enklayve-abc123"
```

### Importance Levels
```bash
--importance "low"      # FYI, no rush
--importance "normal"   # Default
--importance "high"     # Needs attention soon
--importance "urgent"   # CRITICAL, respond ASAP
```

### TTL Guidelines
```bash
# File reservations
--ttl_seconds 3600   # 1 hour - quick fixes
--ttl_seconds 7200   # 2 hours - normal tasks
--ttl_seconds 14400  # 4 hours - complex features
--ttl_seconds 28800  # 8 hours - full day work
```

---

## 🚨 Common Mistakes

### ❌ Don't Do This
```bash
# Closing task without PM approval
bd update task-id --status closed  # ❌ WAIT FOR PM!

# Editing files without reservation
# (Just start editing) ❌ Reserve first!

# Not reporting blockers
# (Staying silent for hours) ❌ Report immediately!

# Using non-existent agent names
--to '["NonExistentAgent"]'  # ❌ Check roster first!
```

### ✅ Do This Instead
```bash
# Always get PM approval before closing
send_message ... "Task complete, awaiting review"
# Then wait for PM to say "approved"
# THEN: bd update task-id --status closed

# Always reserve before editing
file_reservation_paths ... # Then edit

# Report blockers immediately (< 30 min)
send_message ... --importance "urgent"

# Verify agent exists
# Check resource://agents/project-slug first
```

---

## 📞 Getting Help

**Blocked?** Message PM with:
1. What you're working on
2. What's blocking you
3. What you've tried
4. Error logs/screenshots

**Questions?** Reply to the thread with specific questions.

**Emergency?** Use `--importance "urgent" --ack_required true`

---

## 🔗 Full Documentation

- **AGENT_MAIL_GUIDE.md** - Complete guide with examples
- **PM_HANDOFF.md** - Project status and context
- **MCP Server Docs** - API reference

---

**Pro Tip:** Bookmark this file! You'll reference it often. 🚀
