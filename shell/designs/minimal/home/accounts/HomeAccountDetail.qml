pragma ComponentBehavior: Bound

import QtQuick
import "../../../../modules/home"
import "../../accounts"
import ".."

// The selected home account on the accounts kit's frame: its problem
// first with the fix (Sign in, Sign in again), the room of this computer
// (HomeThisComputer: first while none is set), the facts (the config's
// locked: change them there), Test connection, then Sign in, Sign out or
// Remove. Open in browser in the header (Home Assistant's web UI).
//   account: a `state.home.accounts` entry (HomeAccounts.list)
//   signInAgain(): the sign-in steps for it
AccountDetailFrame {
    id: root

    readonly property var line: HomeAccounts.stateOf(a)
    readonly property bool managed: a.source === "config"
    readonly property bool signIn: HomeAccounts.needsSignIn(a)
    // The room card (121): the account in use, connected. First while no
    // room is set, else under the facts.
    readonly property bool room: a.active === true && ["ok", "no_area"].includes(Home.info?.status ?? "")
    readonly property bool noRoom: (Home.info?.area ?? null) === null

    icon: HomeAccounts.kindIcon(a.kind ?? "")
    subtitle: "Home Assistant" + (a.host ? " · " + a.host : "")
    webShown: (a.url ?? "") !== ""
    webName: "Open Home Assistant in the browser"
    onOpenWeb: HomeAccounts.openWeb(a)

    problem: signIn || (a.active === true && (a.status === "error" || a.status === "offline"))
    offline: a.status === "offline" && !signIn
    problemText: signIn ? (a.login === "needed" ? "Sign in needed: this account has no token here yet." : "Home Assistant refused the stored token. Sign in again.") : offline ? "Offline: Home Assistant can't be reached. It is tried again by itself." : line.text + "."
    fixIcon: signIn ? "login" : "network_check"
    fixText: signIn ? (a.login === "needed" ? "Sign in" : "Sign in again") : "Test"
    onFix: signIn ? signInAgain() : HomeAccounts.testAccount(a.name)

    checking: HomeAccounts.check?.step === "checking"
    checkLine: HomeAccounts.check?.account === a.name ? HomeAccounts.checkLine(HomeAccounts.check) : null
    onTest: HomeAccounts.testAccount(a.name)
    onSignOut: HomeAccounts.logout(a.name)
    onRemove: HomeAccounts.remove(a.name)

    HomeThisComputer {
        visible: root.room && root.noRoom
        width: parent.width
    }

    AccountFacts {
        width: parent.width
        keyWidth: HomeLook.accountKey
        facts: [["Server", root.a.url || "hidden", root.managed], ["Sign-in", HomeAccounts.authText(root.a), root.managed && root.file], ["State", root.line.text], ["From", !root.managed ? (root.a.adopted ? "Kept in the app (moved from the config)" : "Added in the app") : "Managed by " + (root.a.managed_by || "the config") + " (address and token source: change them there)", root.managed]]
    }

    HomeThisComputer {
        visible: root.room && !root.noRoom
        width: parent.width
    }
}
