# AskRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Action** | Pointer to **string** | The action to authorize. | [optional] 
**Context** | Pointer to **map[string]interface{}** | Optional resource/attribute context for the decision. | [optional] 
**Amount** | Pointer to **string** | What the call is worth, as a decimal string. Required for an action that has an amount limit. Used by limit rules only. | [optional] 
**Currency** | Pointer to **string** | ISO 4217 code of amount. | [optional] 
**OnBehalfOf** | Pointer to **string** | The user whom the agent acts for (id or email). Used by limit rules with the scope user. | [optional] 
**Audit** | Pointer to **string** | Which decisions go to the audit log. denials (default): refusals only. always: allowed decisions too (agent.capability_check_allowed), for a tool-call hook that wants every decision on record. | [optional] [default to "denials"]
**TaskId** | Pointer to **string** | Agent callers: the task that this question belongs to. Limit rules per task count by it, and it is kept on the action record, so the records of one task can be read together. A value of another form is refused with 400 invalid_request and field task_id. | [optional] 
**ArgumentsDigest** | Pointer to **string** | Agent callers: SHA-256 of the arguments of the call that the question is about. Only the digest is kept, on the action record. | [optional] 

## Methods

### NewAskRequest

`func NewAskRequest() *AskRequest`

NewAskRequest instantiates a new AskRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAskRequestWithDefaults

`func NewAskRequestWithDefaults() *AskRequest`

NewAskRequestWithDefaults instantiates a new AskRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAction

`func (o *AskRequest) GetAction() string`

GetAction returns the Action field if non-nil, zero value otherwise.

### GetActionOk

`func (o *AskRequest) GetActionOk() (*string, bool)`

GetActionOk returns a tuple with the Action field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAction

`func (o *AskRequest) SetAction(v string)`

SetAction sets Action field to given value.

### HasAction

`func (o *AskRequest) HasAction() bool`

HasAction returns a boolean if a field has been set.

### GetContext

`func (o *AskRequest) GetContext() map[string]interface{}`

GetContext returns the Context field if non-nil, zero value otherwise.

### GetContextOk

`func (o *AskRequest) GetContextOk() (*map[string]interface{}, bool)`

GetContextOk returns a tuple with the Context field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetContext

`func (o *AskRequest) SetContext(v map[string]interface{})`

SetContext sets Context field to given value.

### HasContext

`func (o *AskRequest) HasContext() bool`

HasContext returns a boolean if a field has been set.

### GetAmount

`func (o *AskRequest) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *AskRequest) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *AskRequest) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *AskRequest) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *AskRequest) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *AskRequest) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *AskRequest) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *AskRequest) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### GetOnBehalfOf

`func (o *AskRequest) GetOnBehalfOf() string`

GetOnBehalfOf returns the OnBehalfOf field if non-nil, zero value otherwise.

### GetOnBehalfOfOk

`func (o *AskRequest) GetOnBehalfOfOk() (*string, bool)`

GetOnBehalfOfOk returns a tuple with the OnBehalfOf field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOnBehalfOf

`func (o *AskRequest) SetOnBehalfOf(v string)`

SetOnBehalfOf sets OnBehalfOf field to given value.

### HasOnBehalfOf

`func (o *AskRequest) HasOnBehalfOf() bool`

HasOnBehalfOf returns a boolean if a field has been set.

### GetAudit

`func (o *AskRequest) GetAudit() string`

GetAudit returns the Audit field if non-nil, zero value otherwise.

### GetAuditOk

`func (o *AskRequest) GetAuditOk() (*string, bool)`

GetAuditOk returns a tuple with the Audit field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAudit

`func (o *AskRequest) SetAudit(v string)`

SetAudit sets Audit field to given value.

### HasAudit

`func (o *AskRequest) HasAudit() bool`

HasAudit returns a boolean if a field has been set.

### GetTaskId

`func (o *AskRequest) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *AskRequest) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *AskRequest) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *AskRequest) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.

### GetArgumentsDigest

`func (o *AskRequest) GetArgumentsDigest() string`

GetArgumentsDigest returns the ArgumentsDigest field if non-nil, zero value otherwise.

### GetArgumentsDigestOk

`func (o *AskRequest) GetArgumentsDigestOk() (*string, bool)`

GetArgumentsDigestOk returns a tuple with the ArgumentsDigest field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetArgumentsDigest

`func (o *AskRequest) SetArgumentsDigest(v string)`

SetArgumentsDigest sets ArgumentsDigest field to given value.

### HasArgumentsDigest

`func (o *AskRequest) HasArgumentsDigest() bool`

HasArgumentsDigest returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


