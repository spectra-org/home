pragma Singleton

import QtQuick
import Quickshell
import "."
import "../../core"
import "../accounts/accounts.js" as Accounts

// Home's accounts (the accounts kit's provider): every account from
// `state.home.accounts` (source, lock, sign-in; the one in use `active`),
// the sign-in the service runs (`signin`), the last test (`check`), and
// the actions. Accounts added here go to home/accounts.json in the
// service, tokens to the keyring; nothing to the config. The service uses
// the first account; the others wait (no account switch yet).
Singleton {
    id: root

    // The kit's shape: `enabled` for the one in use (the others dimmed).
    readonly property var list: (Home.info?.accounts ?? []).map(a => Object.assign({}, a, {
            enabled: a.active === true && a.status !== "off"
        }))
    readonly property var signin: Home.info?.signin ?? null
    readonly property var problems: list.filter(a => a.enabled && (a.status === "error" || a.login === "needed"))

    function find(name: string): var {
        return list.find(a => a.name === name) ?? null;
    }

    // --- Requests -------------------------------------------------------------

    property int reqSeq: 0
    property var pending: ({})
    function sendReq(type: string, body: var, cb: var): void {
        const req = "a" + (++reqSeq);
        if (Home.fake !== null || !HomeLink.connected) {
            Qt.callLater(() => cb?.({
                    req: req,
                    ok: false,
                    error: "offline"
                }));
            return;
        }
        pending[req] = cb;
        const msg = Object.assign({
            type: type,
            req: req
        }, body);
        HomeLink.send(msg);
    }
    Connections {
        target: HomeLink
        function onAnswered(msg: var): void {
            const cb = root.pending[msg.req];
            delete root.pending[msg.req];
            cb?.(msg);
        }
        function onConnectedChanged(): void {
            if (HomeLink.connected)
                return;
            const all = root.pending;
            root.pending = {};
            for (const k in all) {
                const cb = all[k];
                cb?.({
                    req: k,
                    ok: false,
                    error: "offline"
                });
            }
        }
    }

    // --- Actions --------------------------------------------------------------

    // form: {kind, name, url, method ("browser" | "token"), token}.
    function add(form: var, cb: var): void {
        sendReq("account_add", {
            form: form
        }, cb);
    }
    function login(name: string, form: var, cb: var): void {
        sendReq("account_login", {
            account: name,
            form: form
        }, cb);
    }
    function logout(name: string): void {
        sendReq("account_logout", {
            account: name
        }, null);
    }
    function remove(name: string): void {
        sendReq("account_remove", {
            account: name
        }, null);
    }
    function cancel(): void {
        sendReq("account_cancel", {}, null);
    }
    // A test the service refused or never got.
    property var failedCheck: null
    readonly property var check: failedCheck ?? Home.info?.check ?? null
    function testDone(name: string): var {
        return r => {
            if (!r.ok)
                root.failedCheck = {
                    account: name,
                    step: "done",
                    ok: false,
                    problem: r.error === "offline" ? "no_service" : (r.error ?? "server")
                };
        };
    }
    function test(form: var): void {
        failedCheck = null;
        sendReq("account_test", {
            form: form
        }, testDone((form?.name ?? "").trim()));
    }
    function testAccount(name: string): void {
        failedCheck = null;
        sendReq("account_test", {
            account: name
        }, testDone(name));
    }
    function checkLine(c: var): var {
        return Accounts.checkLine(c, {
            server: "Home Assistant",
            warns: {
                unchecked: "Home Assistant answers; you sign in next (browser or token)."
            },
            problems: {
                auth: ["The token was refused", "Revoked or mistyped? Make a new one in Home Assistant: Profile, Security."],
                not_found: ["Nothing there (404)", "Use the address you open Home Assistant with."],
                wrong_kind: ["That is not a Home Assistant", "Check the address and its port (usually 8123)."],
                no_service: ["The home service is not running", "It runs while home is on; try again in a moment."]
            }
        });
    }
    // The sign-in page of a waiting browser sign-in, opened once (only
    // with a service: never from fake data).
    property string opened: ""
    onSigninChanged: {
        const u = signin?.step === "browser" ? (signin.url ?? "") : "";
        if (u !== "" && u !== opened && HomeLink.connected && Home.fake === null) {
            opened = u;
            AppScope.openUrl(u);
        }
    }
    function openWeb(a: var): void {
        if (a?.url && Home.fake === null)
            AppScope.openUrl(a.url);
    }

    // --- Words ------------------------------------------------------------------

    function kindIcon(kind: string): string {
        return "home";
    }
    function kindTertiary(kind: string): bool {
        return false;
    }
    function errorText(kind: string): string {
        return Accounts.errorText(kind, {
            auth: "Home Assistant refused the token (revoked?)",
            needed: "Sign in needed",
            keyring: "The keyring could not be read",
            token_file: "The token file or command gave nothing",
            not_keyring: "Signed in by a token file or command: change it in the config",
            bad_kind: "Home Assistant only",
            bad_method: "Browser or token only",
            bad_name: "Lower-case letters, digits, '-' and '_'",
            denied: "The sign-in was refused in Home Assistant",
            timed_out: "Nothing came back from the browser in 5 minutes",
            empty: "Paste the token first",
            offline: "The home service is not running"
        });
    }
    function authText(a: var): string {
        return ({
                browser: "Home Assistant sign-in or a long-lived token · keyring",
                file: "Token file or command"
            })[a?.auth ?? ""] ?? "";
    }
    // The account's one state line: {text, tone: ""|"primary"|"error"|"warn", icon}.
    function stateOf(a: var): var {
        if (!a)
            return {
                text: "",
                tone: "",
                icon: ""
            };
        if (a.login === "needed" && a.auth !== "file")
            return {
                text: "Sign in needed",
                tone: "warn",
                icon: "login"
            };
        if (!a.active)
            return {
                text: "Not in use (the first account is)",
                tone: "",
                icon: ""
            };
        if (a.status === "off")
            return {
                text: "Home off",
                tone: "",
                icon: "power_settings_new"
            };
        // A locked keyring (autologin), connects once it unlocks.
        if (a.status === "keyring")
            return {
                text: "Waiting for the keyring to unlock",
                tone: "",
                icon: "lock_clock"
            };
        if (a.status === "connecting")
            return {
                text: "Connecting…",
                tone: "primary",
                icon: "sync"
            };
        if (a.status === "error")
            return {
                text: errorText(a.error ?? ""),
                tone: "error",
                icon: "error"
            };
        if (a.status === "offline")
            return {
                text: "Can't reach Home Assistant",
                tone: "",
                icon: "cloud_off"
            };
        return {
            text: "Connected" + (Home.info?.version ? " · " + Home.info.version : ""),
            tone: "",
            icon: ""
        };
    }
    function needsSignIn(a: var): bool {
        if (!a || a.auth === "file")
            return false;
        return a.login === "needed" || a.login === "expired" || (a.status === "error" && a.error === "auth");
    }
}
