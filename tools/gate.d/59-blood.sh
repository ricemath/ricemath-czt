step "Blood native package"
have blood
node --test tools/test_blood_gate.mjs
sh tools/check_blood.sh
