// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

// Deploy to Base Sepolia:
// forge script script/Deploy.s.sol --rpc-url base_sepolia --broadcast --verify -vvvv
//
// After deploy, copy ABI:
// cp out/TributeWall.sol/TributeWall.json ../cli/abi/TributeWall.json

import {Script, console} from "forge-std/Script.sol";
import {TributeWall} from "../src/TributeWall.sol";

contract DeployTributeWall is Script {
    function run() external returns (TributeWall) {
        uint256 privateKey = vm.envUint("PRIVATE_KEY");
        vm.startBroadcast(privateKey);
        TributeWall tributeWall = new TributeWall();
        vm.stopBroadcast();

        console.log("TributeWall deployed at:", address(tributeWall));
        console.log("Copy this address to cli/.env as CONTRACT_ADDRESS");

        return tributeWall;
    }
}
