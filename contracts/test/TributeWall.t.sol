// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import {Test} from "forge-std/Test.sol";
import {TributeWall} from "../src/TributeWall.sol";

contract TributeWallTest is Test {
    TributeWall public tributeWall;

    function setUp() public {
        tributeWall = new TributeWall();
    }

    function test_SubmitTribute_Success() public {
        address submitter = makeAddr("submitter");
        string memory honoree = "Alice";
        string memory message = "Thank you for inspiring Women of Web3!";

        vm.prank(submitter);
        tributeWall.submitTribute(honoree, message);

        assertEq(tributeWall.getTributeCount(), 1);

        TributeWall.Tribute memory t = tributeWall.getTribute(0);
        assertEq(t.submitter, submitter);
        assertEq(t.honoree, honoree);
        assertEq(t.message, message);
    }

    function test_SubmitTribute_EmptyHonoree_Reverts() public {
        vm.expectRevert(TributeWall.EmptyField.selector);
        tributeWall.submitTribute("", "A message");
    }

    function test_SubmitTribute_EmptyMessage_Reverts() public {
        vm.expectRevert(TributeWall.EmptyField.selector);
        tributeWall.submitTribute("Alice", "");
    }

    function test_SubmitTribute_HonoreeToLong_Reverts() public {
        string memory longHonoree = new string(101);
        vm.expectRevert(abi.encodeWithSelector(TributeWall.ExceedsMaxLength.selector, "honoree"));
        tributeWall.submitTribute(longHonoree, "message");
    }

    function test_GetTribute_OutOfBounds_Reverts() public {
        vm.expectRevert(abi.encodeWithSelector(TributeWall.OutOfBounds.selector, 999));
        tributeWall.getTribute(999);
    }

    function test_GetTributesBySubmitter() public {
        address alice = makeAddr("alice");
        address bob = makeAddr("bob");

        vm.prank(alice);
        tributeWall.submitTribute("Alice", "First tribute from Alice");

        vm.prank(alice);
        tributeWall.submitTribute("Bob", "Second tribute from Alice");

        vm.prank(bob);
        tributeWall.submitTribute("Alice", "Tribute from Bob");

        TributeWall.Tribute[] memory aliceTributes = tributeWall.getTributesBySubmitter(alice);
        assertEq(aliceTributes.length, 2);
    }

    function test_EventEmitted() public {
        address submitter = makeAddr("submitter");
        string memory honoree = "Alice";
        string memory message = "Inspiring leader!";

        vm.expectEmit(true, true, false, true);
        emit TributeWall.TributeAdded(submitter, honoree, 0);

        vm.prank(submitter);
        tributeWall.submitTribute(honoree, message);
    }
}
