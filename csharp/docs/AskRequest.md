# LumoAuth.ApiClient.Model.AskRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Action** | **string** | The action to authorize. | [optional] 
**Context** | **Object** | Optional resource/attribute context for the decision. | [optional] 
**Amount** | **string** | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. | [optional] 
**Currency** | **string** | ISO 4217 code of amount. | [optional] 
**OnBehalfOf** | **string** | The user whom the agent acts for (id or email). Used by limit rules with the scope user. | [optional] 
**Audit** | **string** | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. | [optional] [default to AuditEnum.Denials]
**TaskId** | **string** | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. | [optional] 
**ArgumentsDigest** | **string** | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

