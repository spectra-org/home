pragma ComponentBehavior: Bound

import QtQuick
import "../../../../core"
import "../../../../modules/home"
import "../../accounts"
import "../.."
import ".."

// Home's accounts page (the accounts kit's page): the accounts on the left, the selected one's
// detail or the add / sign-in steps on the right.
AccountsPage {
    id: root

    provider: HomeAccounts
    addHint: "Home Assistant"
    backSize: "sm"
    listWidth: HomeLook.accountList
    narrowAt: HomeLook.accountsNarrow

    detail: Component {
        HomeAccountDetail {
            account: root.account
            onSignInAgain: root.again = root.account?.name ?? ""
        }
    }
    add: Component {
        HomeAccountAdd {
            again: root.again !== "" ? HomeAccounts.find(root.again) : null
            onFinished: name => root.finished(name)
            onCancelled: root.cancelled()
        }
    }
}
