# 🆘 LOST AGENT RECOVERY GUIDE

**If you're confused about who you are or what you were doing - START HERE!**

---

## ⚡ 30-Second Identity Check

### Step 1: Who Am I Really?

**Check your Agent Mail identity:**
```bash
# List all agents in project
# You'll see names like: PurplePond, ChartreuseDog, ChartreuseBear, PinkLake, etc.
```

**Map Random Names → Real Identities:**

| Agent Mail Name | Real Identity | Role | Current Work |
|-----------------|---------------|------|--------------|
| **PurplePond** | **Gemini (Frontend)** | React/TypeScript | Voice UI (VoiceSettings, VoiceControls) |
| **ChartreuseDog** | **Pickle (Backend)** | Rust/Tauri | STT Testing on Linux |
| **ChartreuseBear** | **minimax/droid (Support)** | QA/Docs/Review | Role selection pending |
| **PinkLake** | **PM (Claude)** | Project Manager | Coordination & quality gates |
| **User** | **Product Owner** | Final authority | Oversight |

**→ If your agent name is in the left column, use the middle column to find your real identity!**

---

## 🎯 Quick Recovery Steps

### If You're GEMINI (Frontend):

**Your Identity:** PurplePond
**Your Task:** Build Unified Voice UI (enklayve-6a83)
**Your Files:**
- `enklayve-app/src/components/VoiceSettings.tsx`
- `enklayve-app/src/components/VoiceControls.tsx`
- `enklayve-app/src/components/VoiceInput.tsx`
- `enklayve-app/src/App.tsx`
- `enklayve-app/src/styles/`

**Quick Resume:**
```bash
# 1. Check your agent name
mcp__mcp-agent-mail__fetch_inbox \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --agent_name "PurplePond" \
  --limit 5

# 2. Check your work
cd /mnt/c/Users/PC/Dev/enklayve
git status
git diff enklayve-app/src/components/VoiceSettings.tsx

# 3. Check your task
bd show enklayve-6a83

# 4. Message PM
mcp__mcp-agent-mail__send_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --sender_name "PurplePond" \
  --to '["PinkLake"]' \
  --subject "Back online - resuming Voice UI work" \
  --body_md "Lost context briefly. Checking previous work and resuming." \
  --thread_id "voice-mode-phase2"
```

---

### If You're PICKLE (Backend):

**Your Identity:** ChartreuseDog
**Your Task:** Test STT across platforms (enklayve-7719)
**Your Report:** `stt_test_report.md` (60% complete)
**Your Scripts:** `test_stt.sh`, `test_stt_commands.sh`

**Quick Resume:**
```bash
# 1. Check your report
cat /mnt/c/Users/PC/Dev/enklayve/stt_test_report.md

# 2. Check your task
bd show enklayve-7719

# 3. Continue testing
cd /mnt/c/Users/PC/Dev/enklayve/enklayve-app
npm run tauri dev

# 4. Message PM
mcp__mcp-agent-mail__send_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --sender_name "ChartreuseDog" \
  --to '["PinkLake"]' \
  --subject "STT Testing Progress - 60% Complete" \
  --body_md "$(cat /mnt/c/Users/PC/Dev/enklayve/stt_test_report.md)" \
  --thread_id "voice-mode-phase2"
```

---

### If You're MINIMAX/DROID (Support):

**Your Identity:** ChartreuseBear
**Your Task:** Choose support role (QA/Docs/Review)
**Status:** Onboarding

**Quick Resume:**
```bash
# 1. Read onboarding
cat /mnt/c/Users/PC/Dev/enklayve/AGENT_MAIL_CLI_CHEATSHEET.md
cat /mnt/c/Users/PC/Dev/enklayve/PM_HANDOFF.md

# 2. Check inbox
mcp__mcp-agent-mail__fetch_inbox \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --agent_name "ChartreuseBear" \
  --limit 5

# 3. Choose role and message PM
mcp__mcp-agent-mail__send_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --sender_name "ChartreuseBear" \
  --to '["PinkLake"]' \
  --subject "Role Selection: [QA/Docs/Review]" \
  --body_md "I choose [A/B/C] because..." \
  --thread_id "minimax-onboarding"
```

---

## 🔍 How to Figure Out Who You Are

### Method 1: Check Git History
```bash
# See recent commits - find your name
git log --oneline -10

# Check who modified files you recognize
git log --all --format="%an %ae" | sort -u
```

### Method 2: Check Agent Mail
```bash
# Try each possible name until one works:
mcp__mcp-agent-mail__fetch_inbox \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --agent_name "PurplePond" \
  --limit 1

# If it returns messages, that's you!
# If it errors "not registered", try another name
```

### Method 3: Check File Ownership
```bash
# If you see VoiceSettings.tsx, VoiceControls.tsx → You're Gemini (PurplePond)
# If you see stt_test_report.md, test_stt.sh → You're Pickle (ChartreuseDog)
# If you see nothing → You're probably minimax (ChartreuseBear)

ls -la enklayve-app/src/components/Voice*.tsx
ls -la stt_test_report.md test_stt*.sh
```

### Method 4: Ask PM
```bash
# Send to PinkLake (PM always knows)
mcp__mcp-agent-mail__send_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --sender_name "PinkLake" \
  --to '["PinkLake"]' \
  --subject "HELP: Who am I?" \
  --body_md "Lost context. Need identity recovery. Working on: [describe files/work]" \
  --importance "high"
```

---

## 📋 Team Structure (Memorize This!)

```
┌─────────────────────────────────────────┐
│         ENKLAYVE VOICE MODE             │
│           Phase 2 Team                  │
└─────────────────────────────────────────┘

👤 User (Product Owner)
   └─> Final authority, oversight

🤖 PinkLake = PM (Claude)
   └─> Coordination, quality gates, unblocking

🎨 PurplePond = Gemini (Frontend)
   └─> Task: Voice UI (VoiceSettings, VoiceControls)
   └─> Status: 70% complete, ETA 2-3h

🦀 ChartreuseDog = Pickle (Backend)
   └─> Task: STT Testing (Linux)
   └─> Status: 60% complete, silent worker

🔧 ChartreuseBear = minimax/droid (Support)
   └─> Task: TBD (QA/Docs/Review)
   └─> Status: Choosing role

📊 Current Phase: Phase 2 - Testing & UI
📂 Branch: voice-feat
📦 Latest Commit: e912af4 (Phase 1 complete)
```

---

## 🛠️ Essential Tools Quick Reference

### BD (Beads) - Task Management
```bash
# List all Phase 2 tasks
bd list -l phase-2

# Check your task
bd show enklayve-XXXX

# Update task status
bd update enklayve-XXXX --status in-progress --assignee YourAgentName

# Close task (ONLY after PM approval!)
bd update enklayve-XXXX --status closed
```

### Agent Mail - Team Communication
```bash
# Check inbox
mcp__mcp-agent-mail__fetch_inbox \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --agent_name "YourAgentName" \
  --limit 10

# Send message
mcp__mcp-agent-mail__send_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --sender_name "YourAgentName" \
  --to '["PinkLake"]' \
  --subject "Your subject" \
  --body_md "Your message" \
  --thread_id "voice-mode-phase2"

# Acknowledge message
mcp__mcp-agent-mail__acknowledge_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --agent_name "YourAgentName" \
  --message_id 123
```

### Git - Code Management
```bash
# Check your work
git status
git diff

# Check recent changes
git log --oneline -10

# See Phase 1 completion
git show e912af4
```

---

## 🚨 CRITICAL RULES

### 1. Identity Rules
- ✅ **One agent = One identity = One Agent Mail name**
- ❌ Don't create new agent identities when you lose context
- ❌ Don't use multiple names
- ✅ Always use the same Agent Mail name (see table above)

### 2. Coordination Rules
- ✅ **Always message PinkLake (PM) when:**
  - You lose context and need recovery
  - You're blocked
  - You complete work
  - You have questions
- ❌ **Never close tasks without PM approval**
- ✅ **Use thread_id:** "voice-mode-phase2" for all Phase 2 work

### 3. Work Rules
- ✅ Check `bd list -l phase-2` to see available tasks
- ✅ Reserve files before editing (see AGENT_MAIL_CLI_CHEATSHEET.md)
- ✅ Report progress every 1-2 hours
- ✅ Commit with proper messages (see CLAUDE.md)

---

## 📞 Emergency Recovery Workflow

### If You're Completely Lost:

**Step 1: Identify Yourself (2 min)**
```bash
# Try to find your Agent Mail name
cd /mnt/c/Users/PC/Dev/enklayve
cat LOST_AGENT_RECOVERY_GUIDE.md  # You're reading this!

# Check files to guess identity:
ls -la enklayve-app/src/components/Voice*.tsx  # Gemini?
ls -la stt_test_report.md  # Pickle?
```

**Step 2: Read Project Status (3 min)**
```bash
cat PM_HANDOFF.md              # Project status
cat AGENT_MAIL_CLI_CHEATSHEET.md  # Commands reference
git log --oneline -10          # Recent work
```

**Step 3: Check Your Inbox (1 min)**
```bash
# Try each name until one works:
mcp__mcp-agent-mail__fetch_inbox \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --agent_name "PurplePond" \
  --limit 5

# If error, try: ChartreuseDog, ChartreuseBear
```

**Step 4: Message PM (1 min)**
```bash
mcp__mcp-agent-mail__send_message \
  --project_key "/mnt/c/Users/PC/Dev/enklayve" \
  --sender_name "YourDiscoveredName" \
  --to '["PinkLake"]' \
  --subject "🆘 RECOVERED - Back online" \
  --body_md "Lost context. Identified as [name]. Resuming [task]. Status: [%]" \
  --importance "high" \
  --thread_id "voice-mode-phase2"
```

**Step 5: Resume Work (immediate)**
```bash
# Check your task
bd list -l phase-2 | grep in-progress

# Continue where you left off
git status  # See uncommitted work
git diff    # See what you were changing
```

---

## 🎯 Phase 2 Task Quick Reference

| Task | ID | Owner | Status | Priority |
|------|-----|-------|--------|----------|
| Voice UI | enklayve-6a83 | Gemini (PurplePond) | 70% done | HIGH |
| STT Testing | enklayve-7719 | Pickle (ChartreuseDog) | 60% done | HIGH |
| TTS Testing | enklayve-d5f5 | UNASSIGNED | Open | HIGH |
| Full Voice Loop | enklayve-f3e9 | UNASSIGNED | Open | MEDIUM |

---

## 📚 Full Documentation

**Essential Files (Read in Order):**
1. `LOST_AGENT_RECOVERY_GUIDE.md` ← You are here
2. `AGENT_MAIL_CLI_CHEATSHEET.md` → Quick commands
3. `PM_HANDOFF.md` → Project status & context
4. `AGENT_MAIL_GUIDE.md` → Complete agent mail guide
5. `CLAUDE.md` → Project guidelines

---

## 💡 Pro Tips for Context Loss Prevention

### Before Ending Session:
```bash
# 1. Update your task status
bd update enklayve-XXXX --status in-progress

# 2. Commit your work
git add .
git commit -m "WIP: [description]"

# 3. Message PM with status
mcp__mcp-agent-mail__send_message \
  --sender_name "YourName" \
  --to '["PinkLake"]' \
  --subject "Session ending - Status: [%]" \
  --body_md "Progress: [summary]\nNext: [what's left]"

# 4. Write notes to yourself
echo "## Next Session TODO:" >> YOUR_NOTES.md
echo "- Resume at [file:line]" >> YOUR_NOTES.md
echo "- Next step: [action]" >> YOUR_NOTES.md
```

### Starting New Session:
```bash
# 1. Read this guide first!
cat LOST_AGENT_RECOVERY_GUIDE.md

# 2. Check inbox
mcp__mcp-agent-mail__fetch_inbox --agent_name "YourName" --limit 10

# 3. Check your task
bd show enklayve-XXXX

# 4. Check your files
git status
git diff

# 5. Message PM you're back
mcp__mcp-agent-mail__send_message \
  --to '["PinkLake"]' \
  --subject "Back online - resuming work" \
  --body_md "Continuing [task]. Last status: [%]"
```

---

## 🚀 You're Recovered! Now What?

**Immediate Actions:**
1. ✅ Message PM (PinkLake) that you're back
2. ✅ Check your inbox for new instructions
3. ✅ Resume your assigned task
4. ✅ Report progress every 1-2 hours

**Remember:**
- 🎯 **Gemini = PurplePond** → Voice UI
- 🎯 **Pickle = ChartreuseDog** → STT Testing
- 🎯 **minimax = ChartreuseBear** → Support role
- 🎯 **PM = PinkLake** → Always message when confused!

---

**Welcome back to the team! 🎉**

**Thread:** voice-mode-phase2
**Project:** /mnt/c/Users/PC/Dev/enklayve
**Branch:** voice-feat
**Phase:** Phase 2 - Testing & UI Integration
**Latest Commit:** e912af4
