# The core's code as main has it, with the branch's tests put back after.
git fetch -q --depth 1 https://github.com/IPedrax/bimcraft $(git ls-remote https://github.com/IPedrax/bimcraft main | cut -f1) || exit 1
git log -1 --oneline FETCH_HEAD
git checkout -q FETCH_HEAD -- crates/core/src
