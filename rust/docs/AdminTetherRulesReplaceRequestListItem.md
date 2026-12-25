# AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**name** | **String** |  | 
**effect** | **String** | ask: the action waits until a person answers; without an answer in time it is blocked. | 
**enabled** | Option<**bool**> |  | [optional][default to true]
**severity** | Option<**String**> | How serious a match is, for alerts. | [optional][default to Medium]
**mode** | Option<**String**> | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional][default to Enforce]
**monitor_until** | Option<[**String**](string.md)> | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional]
**approver** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | Ask rules only: who answers. `{\"type\":\"admins\"}` (default), `{\"type\":\"user\",\"user_id\":\"<id of a user of this organization>\"}` or `{\"type\":\"self\"}` (the developer confirms in the coding tool). | [optional]
**r#match** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | 
**message** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


