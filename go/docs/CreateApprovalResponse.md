# CreateApprovalResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ApprovalToken** | Pointer to **string** |  | [optional] 
**Status** | Pointer to **string** |  | [optional] 
**ExpiresAt** | Pointer to **time.Time** |  | [optional] 
**TaskId** | Pointer to **string** |  | [optional] 
**Impact** | Pointer to **string** |  | [optional] 
**Delivery** | Pointer to **[]string** | Where the request went: &#x60;push&#x60; (the LumoAuth app), &#x60;slack&#x60;, &#x60;discord&#x60;, &#x60;inbox&#x60; (the owner&#39;s approvals inbox in the portal; only for a request without on_behalf_of). | [optional] 
**ApprovalUrl** | Pointer to **string** | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. | [optional] 

## Methods

### NewCreateApprovalResponse

`func NewCreateApprovalResponse() *CreateApprovalResponse`

NewCreateApprovalResponse instantiates a new CreateApprovalResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCreateApprovalResponseWithDefaults

`func NewCreateApprovalResponseWithDefaults() *CreateApprovalResponse`

NewCreateApprovalResponseWithDefaults instantiates a new CreateApprovalResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetApprovalToken

`func (o *CreateApprovalResponse) GetApprovalToken() string`

GetApprovalToken returns the ApprovalToken field if non-nil, zero value otherwise.

### GetApprovalTokenOk

`func (o *CreateApprovalResponse) GetApprovalTokenOk() (*string, bool)`

GetApprovalTokenOk returns a tuple with the ApprovalToken field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApprovalToken

`func (o *CreateApprovalResponse) SetApprovalToken(v string)`

SetApprovalToken sets ApprovalToken field to given value.

### HasApprovalToken

`func (o *CreateApprovalResponse) HasApprovalToken() bool`

HasApprovalToken returns a boolean if a field has been set.

### GetStatus

`func (o *CreateApprovalResponse) GetStatus() string`

GetStatus returns the Status field if non-nil, zero value otherwise.

### GetStatusOk

`func (o *CreateApprovalResponse) GetStatusOk() (*string, bool)`

GetStatusOk returns a tuple with the Status field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStatus

`func (o *CreateApprovalResponse) SetStatus(v string)`

SetStatus sets Status field to given value.

### HasStatus

`func (o *CreateApprovalResponse) HasStatus() bool`

HasStatus returns a boolean if a field has been set.

### GetExpiresAt

`func (o *CreateApprovalResponse) GetExpiresAt() time.Time`

GetExpiresAt returns the ExpiresAt field if non-nil, zero value otherwise.

### GetExpiresAtOk

`func (o *CreateApprovalResponse) GetExpiresAtOk() (*time.Time, bool)`

GetExpiresAtOk returns a tuple with the ExpiresAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExpiresAt

`func (o *CreateApprovalResponse) SetExpiresAt(v time.Time)`

SetExpiresAt sets ExpiresAt field to given value.

### HasExpiresAt

`func (o *CreateApprovalResponse) HasExpiresAt() bool`

HasExpiresAt returns a boolean if a field has been set.

### GetTaskId

`func (o *CreateApprovalResponse) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *CreateApprovalResponse) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *CreateApprovalResponse) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *CreateApprovalResponse) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.

### GetImpact

`func (o *CreateApprovalResponse) GetImpact() string`

GetImpact returns the Impact field if non-nil, zero value otherwise.

### GetImpactOk

`func (o *CreateApprovalResponse) GetImpactOk() (*string, bool)`

GetImpactOk returns a tuple with the Impact field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetImpact

`func (o *CreateApprovalResponse) SetImpact(v string)`

SetImpact sets Impact field to given value.

### HasImpact

`func (o *CreateApprovalResponse) HasImpact() bool`

HasImpact returns a boolean if a field has been set.

### GetDelivery

`func (o *CreateApprovalResponse) GetDelivery() []string`

GetDelivery returns the Delivery field if non-nil, zero value otherwise.

### GetDeliveryOk

`func (o *CreateApprovalResponse) GetDeliveryOk() (*[]string, bool)`

GetDeliveryOk returns a tuple with the Delivery field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDelivery

`func (o *CreateApprovalResponse) SetDelivery(v []string)`

SetDelivery sets Delivery field to given value.

### HasDelivery

`func (o *CreateApprovalResponse) HasDelivery() bool`

HasDelivery returns a boolean if a field has been set.

### GetApprovalUrl

`func (o *CreateApprovalResponse) GetApprovalUrl() string`

GetApprovalUrl returns the ApprovalUrl field if non-nil, zero value otherwise.

### GetApprovalUrlOk

`func (o *CreateApprovalResponse) GetApprovalUrlOk() (*string, bool)`

GetApprovalUrlOk returns a tuple with the ApprovalUrl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApprovalUrl

`func (o *CreateApprovalResponse) SetApprovalUrl(v string)`

SetApprovalUrl sets ApprovalUrl field to given value.

### HasApprovalUrl

`func (o *CreateApprovalResponse) HasApprovalUrl() bool`

HasApprovalUrl returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


