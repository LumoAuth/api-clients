# # AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional]
**name** | **string** |  |
**effect** | **string** | ask: the action waits until a person answers; without an answer in time it is blocked. |
**enabled** | **bool** |  | [optional] [default to true]
**severity** | **string** | How serious a match is, for alerts. | [optional] [default to 'medium']
**mode** | **string** | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional] [default to 'enforce']
**monitorUntil** | **\DateTime** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional]
**approver** | **array<string,mixed>** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). | [optional]
**match** | **array<string,string[]>** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. |
**message** | **string** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
