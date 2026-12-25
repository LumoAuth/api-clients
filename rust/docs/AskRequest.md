# AskRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**action** | Option<**String**> | The action to authorize. | [optional]
**context** | Option<[**serde_json::Value**](.md)> | Optional resource/attribute context for the decision. | [optional]
**amount** | Option<**String**> | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. | [optional]
**currency** | Option<**String**> | ISO 4217 code of amount. | [optional]
**on_behalf_of** | Option<**String**> | The user whom the agent acts for (id or email). Used by limit rules with the scope user. | [optional]
**audit** | Option<**String**> | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. | [optional][default to Denials]
**task_id** | Option<**String**> | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. | [optional]
**arguments_digest** | Option<**String**> | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


