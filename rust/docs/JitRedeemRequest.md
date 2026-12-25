# JitRedeemRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**grant_id** | Option<**String**> | Only when the caller authenticates with the agent credential: the `grant_id` of the token response (the token's `jti`). Leave it out when the Authorization header carries the just-in-time token itself. | [optional]
**call_sha256** | Option<**String**> | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\"arguments\": <arguments object>, \"name\": <tool or action name>}. Required when the grant is bound to a call. | [optional]
**amount** | Option<**String**> | Amount of the call that is about to run, as a decimal string. Required when the grant carries an amount and is not bound to a call. | [optional]
**currency** | Option<**String**> | ISO 4217 code of `amount`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


