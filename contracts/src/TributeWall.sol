// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

/**
 * @title TributeWall
 * @author Women of Web3
 * @notice A contract for submitting and retrieving tributes honoring individuals.
 * @dev Stores tributes in a dynamic array with validation on input lengths.
 */
contract TributeWall {
    /**
     * @notice A tribute honoring a person with a message.
     * @param submitter Address that submitted the tribute.
     * @param honoree Name of the person being honored.
     * @param message Content of the tribute.
     * @param timestamp When the tribute was submitted (block.timestamp).
     */
    struct Tribute {
        address submitter;
        string honoree;
        string message;
        uint256 timestamp;
    }

    /// @notice Maximum length for the honoree field (characters).
    uint256 public constant MAX_HONOREE_LENGTH = 100;

    /// @notice Maximum length for the message field (characters).
    uint256 public constant MAX_MESSAGE_LENGTH = 500;

    /// @notice Array of all tributes.
    Tribute[] public tributes;

    /// @notice Emitted when a new tribute is submitted.
    /// @param submitter Address that submitted the tribute.
    /// @param honoree Name of the person being honored.
    /// @param id Index of the tribute in the tributes array.
    event TributeAdded(address indexed submitter, string honoree, uint256 indexed id);

    /// @notice Thrown when honoree or message is empty.
    error EmptyField();

    /// @notice Thrown when a string field exceeds its maximum length.
    /// @param field Name of the field that exceeded the limit.
    error ExceedsMaxLength(string field);

    /// @notice Thrown when querying a tribute ID that does not exist.
    /// @param id The invalid tribute ID.
    error OutOfBounds(uint256 id);

    /**
     * @notice Submit a new tribute honoring someone.
     * @param honoree Name of the person being honored (max 100 characters).
     * @param message Content of the tribute (max 500 characters).
     * @dev Reverts with EmptyField if either parameter is empty.
     * @dev Reverts with ExceedsMaxLength if honoree or message exceeds limits.
     */
    function submitTribute(string calldata honoree, string calldata message) external {
        if (bytes(honoree).length == 0 || bytes(message).length == 0) {
            revert EmptyField();
        }
        if (bytes(honoree).length > MAX_HONOREE_LENGTH) {
            revert ExceedsMaxLength("honoree");
        }
        if (bytes(message).length > MAX_MESSAGE_LENGTH) {
            revert ExceedsMaxLength("message");
        }

        uint256 id = tributes.length;
        tributes.push(Tribute({
            submitter: msg.sender,
            honoree: honoree,
            message: message,
            timestamp: block.timestamp
        }));
        emit TributeAdded(msg.sender, honoree, id);
    }

    /**
     * @notice Get a tribute by its ID.
     * @param id Index of the tribute in the tributes array.
     * @return The Tribute struct at the given index.
     * @dev Reverts with OutOfBounds if id is invalid.
     */
    function getTribute(uint256 id) external view returns (Tribute memory) {
        if (id >= tributes.length) {
            revert OutOfBounds(id);
        }
        return tributes[id];
    }

    /**
     * @notice Get the total number of tributes.
     * @return The length of the tributes array.
     */
    function getTributeCount() external view returns (uint256) {
        return tributes.length;
    }

    /**
     * @notice Get all tributes submitted by a specific address.
     * @param submitter Address to filter tributes by.
     * @return Array of tributes submitted by the given address.
     */
    function getTributesBySubmitter(address submitter) external view returns (Tribute[] memory) {
        uint256 count;
        for (uint256 i; i < tributes.length; ++i) {
            if (tributes[i].submitter == submitter) {
                ++count;
            }
        }

        Tribute[] memory result = new Tribute[](count);
        uint256 j;
        for (uint256 i; i < tributes.length; ++i) {
            if (tributes[i].submitter == submitter) {
                result[j] = tributes[i];
                ++j;
            }
        }
        return result;
    }
}
