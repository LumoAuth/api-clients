# McpServerToolAuthorizeRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Subject** | [**McpServerToolAuthorizeRequestSubject**](McpServerToolAuthorizeRequestSubject.md) |  | 
**Tool** | Pointer to **string** |  | [optional] 
**Tools** | Pointer to **[]string** | Several tools at once, for filtering a tool list. Use &#x60;tool&#x60; or &#x60;tools&#x60;, not both. | [optional] 
**Approval** | Pointer to **string** | The MCP server found a person&#39;s approval for this call in the caller&#39;s token (for a tool whose rule is &#x60;ask&#x60;). | [optional] 
**OnBehalfOf** | Pointer to **string** | Single form, agent subject: the user whom the agent acts for (the &#x60;sub&#x60; of a delegated token). Limit rules with the scope &#x60;user&#x60; count per this user. | [optional] 
**Actor** | Pointer to [**McpServerToolAuthorizeRequestActor**](McpServerToolAuthorizeRequestActor.md) |  | [optional] 
**Amount** | Pointer to **string** | Single form: the amount of the call, for limit rules that sum amounts. With &#x60;currency&#x60;. | [optional] 
**Currency** | Pointer to **string** |  | [optional] 
**TaskId** | Pointer to **string** | Single form: the task of the call, for limit rules per task. | [optional] 

## Methods

### NewMcpServerToolAuthorizeRequest

`func NewMcpServerToolAuthorizeRequest(subject McpServerToolAuthorizeRequestSubject, ) *McpServerToolAuthorizeRequest`

NewMcpServerToolAuthorizeRequest instantiates a new McpServerToolAuthorizeRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerToolAuthorizeRequestWithDefaults

`func NewMcpServerToolAuthorizeRequestWithDefaults() *McpServerToolAuthorizeRequest`

NewMcpServerToolAuthorizeRequestWithDefaults instantiates a new McpServerToolAuthorizeRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetSubject

`func (o *McpServerToolAuthorizeRequest) GetSubject() McpServerToolAuthorizeRequestSubject`

GetSubject returns the Subject field if non-nil, zero value otherwise.

### GetSubjectOk

`func (o *McpServerToolAuthorizeRequest) GetSubjectOk() (*McpServerToolAuthorizeRequestSubject, bool)`

GetSubjectOk returns a tuple with the Subject field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSubject

`func (o *McpServerToolAuthorizeRequest) SetSubject(v McpServerToolAuthorizeRequestSubject)`

SetSubject sets Subject field to given value.


### GetTool

`func (o *McpServerToolAuthorizeRequest) GetTool() string`

GetTool returns the Tool field if non-nil, zero value otherwise.

### GetToolOk

`func (o *McpServerToolAuthorizeRequest) GetToolOk() (*string, bool)`

GetToolOk returns a tuple with the Tool field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTool

`func (o *McpServerToolAuthorizeRequest) SetTool(v string)`

SetTool sets Tool field to given value.

### HasTool

`func (o *McpServerToolAuthorizeRequest) HasTool() bool`

HasTool returns a boolean if a field has been set.

### GetTools

`func (o *McpServerToolAuthorizeRequest) GetTools() []string`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *McpServerToolAuthorizeRequest) GetToolsOk() (*[]string, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *McpServerToolAuthorizeRequest) SetTools(v []string)`

SetTools sets Tools field to given value.

### HasTools

`func (o *McpServerToolAuthorizeRequest) HasTools() bool`

HasTools returns a boolean if a field has been set.

### GetApproval

`func (o *McpServerToolAuthorizeRequest) GetApproval() string`

GetApproval returns the Approval field if non-nil, zero value otherwise.

### GetApprovalOk

`func (o *McpServerToolAuthorizeRequest) GetApprovalOk() (*string, bool)`

GetApprovalOk returns a tuple with the Approval field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApproval

`func (o *McpServerToolAuthorizeRequest) SetApproval(v string)`

SetApproval sets Approval field to given value.

### HasApproval

`func (o *McpServerToolAuthorizeRequest) HasApproval() bool`

HasApproval returns a boolean if a field has been set.

### GetOnBehalfOf

`func (o *McpServerToolAuthorizeRequest) GetOnBehalfOf() string`

GetOnBehalfOf returns the OnBehalfOf field if non-nil, zero value otherwise.

### GetOnBehalfOfOk

`func (o *McpServerToolAuthorizeRequest) GetOnBehalfOfOk() (*string, bool)`

GetOnBehalfOfOk returns a tuple with the OnBehalfOf field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOnBehalfOf

`func (o *McpServerToolAuthorizeRequest) SetOnBehalfOf(v string)`

SetOnBehalfOf sets OnBehalfOf field to given value.

### HasOnBehalfOf

`func (o *McpServerToolAuthorizeRequest) HasOnBehalfOf() bool`

HasOnBehalfOf returns a boolean if a field has been set.

### GetActor

`func (o *McpServerToolAuthorizeRequest) GetActor() McpServerToolAuthorizeRequestActor`

GetActor returns the Actor field if non-nil, zero value otherwise.

### GetActorOk

`func (o *McpServerToolAuthorizeRequest) GetActorOk() (*McpServerToolAuthorizeRequestActor, bool)`

GetActorOk returns a tuple with the Actor field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActor

`func (o *McpServerToolAuthorizeRequest) SetActor(v McpServerToolAuthorizeRequestActor)`

SetActor sets Actor field to given value.

### HasActor

`func (o *McpServerToolAuthorizeRequest) HasActor() bool`

HasActor returns a boolean if a field has been set.

### GetAmount

`func (o *McpServerToolAuthorizeRequest) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *McpServerToolAuthorizeRequest) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *McpServerToolAuthorizeRequest) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *McpServerToolAuthorizeRequest) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *McpServerToolAuthorizeRequest) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *McpServerToolAuthorizeRequest) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *McpServerToolAuthorizeRequest) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *McpServerToolAuthorizeRequest) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### GetTaskId

`func (o *McpServerToolAuthorizeRequest) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *McpServerToolAuthorizeRequest) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *McpServerToolAuthorizeRequest) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *McpServerToolAuthorizeRequest) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


