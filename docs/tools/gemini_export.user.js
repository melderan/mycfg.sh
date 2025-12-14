// ==UserScript==
// @name         Gemini Chat Exporter
// @namespace    http://tampermonkey.net/
// @version      1.0
// @description  Export Gemini chat history to Markdown
// @author       Melderan & Gemini
// @match        https://gemini.google.com/*
// @grant        none
// ==/UserScript==

(function() {
    'use strict';

    function createButton() {
        const btn = document.createElement('button');
        btn.innerText = '💾 Export Chat';
        btn.style.position = 'fixed';
        btn.style.bottom = '20px';
        btn.style.right = '20px';
        btn.style.zIndex = '9999';
        btn.style.padding = '10px 15px';
        btn.style.backgroundColor = '#1e1e1e';
        btn.style.color = '#fff';
        btn.style.border = '1px solid #444';
        btn.style.borderRadius = '5px';
        btn.style.cursor = 'pointer';
        btn.style.fontFamily = 'monospace';
        btn.style.boxShadow = '0 2px 5px rgba(0,0,0,0.2)';

        btn.onclick = exportChat;
        document.body.appendChild(btn);
    }

    function exportChat() {
        // Attempt to find conversation turns
        // Note: Gemini classes are obfuscated and change often. 
        // We rely on the structure of user-query and model-response containers if possible,
        // or fall back to main content scraping.

        let markdown = "# Gemini Chat Export\n\n";
        const turns = document.querySelectorAll('message-content'); // Common custom element for message content

        if (turns.length > 0) {
            turns.forEach((turn, index) => {
                const text = turn.innerText;
                // Heuristic: Odd indexes are usually model, Even are user (starts with user)
                // But safer to check parent attributes if available. 
                // For now, we just dump the text blocks.
                
                // Let's try to determine who spoke based on context (often messy in DOM)
                const isUser = turn.closest('.user-query') !== null;
                const isModel = turn.closest('.model-response') !== null;
                
                let speaker = "Unknown";
                if (isUser) speaker = "User";
                if (isModel) speaker = "Gemini";
                
                // Fallback: If classes are missing, assume alternating
                if (speaker === "Unknown") {
                     speaker = (index % 2 === 0) ? "User" : "Gemini";
                }

                markdown += `## ${speaker}\n\n${text}\n\n---\n\n`;
            });
        } else {
            // Fallback for when 'message-content' isn't used
            const main = document.querySelector('main');
            if (main) {
                markdown += main.innerText;
            } else {
                alert("Could not find chat content!");
                return;
            }
        }

        const blob = new Blob([markdown], { type: 'text/markdown' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `gemini_chat_${new Date().toISOString().slice(0,10)}.md`;
        a.click();
        URL.revokeObjectURL(url);
    }

    // Wait for load
    window.addEventListener('load', () => {
        setTimeout(createButton, 2000); // Small delay to ensure render
    });

})();
