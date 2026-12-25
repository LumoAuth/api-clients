# AgentApprovalRedeemRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**call_sha256** | Option<**String**> | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\"arguments\": <arguments object>, \"name\": <tool or action name>}. Required when the approval is bound to a call. | [optional]
**amount** | Option<**String**> | Amount of the call that is about to run. Required when the approval carries an amount and is not bound to a call. | [optional]
**currency** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


