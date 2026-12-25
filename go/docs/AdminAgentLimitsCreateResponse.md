# AdminAgentLimitsCreateResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to **map[string]interface{}** | A limit rule: limit_id, agent_id, action, scope, window, max_count, max_amount, currency, on_exceed, enabled, description (the rule as a sentence), created_at, updated_at, and what it has counted in the window that is running now: used_count, used_amount, window_ends_at. | [optional] 

## Methods

### NewAdminAgentLimitsCreateResponse

`func NewAdminAgentLimitsCreateResponse() *AdminAgentLimitsCreateResponse`

NewAdminAgentLimitsCreateResponse instantiates a new AdminAgentLimitsCreateResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentLimitsCreateResponseWithDefaults

`func NewAdminAgentLimitsCreateResponseWithDefaults() *AdminAgentLimitsCreateResponse`

NewAdminAgentLimitsCreateResponseWithDefaults instantiates a new AdminAgentLimitsCreateResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminAgentLimitsCreateResponse) GetData() map[string]interface{}`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminAgentLimitsCreateResponse) GetDataOk() (*map[string]interface{}, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminAgentLimitsCreateResponse) SetData(v map[string]interface{})`

SetData sets Data field to given value.

### HasData

`func (o *AdminAgentLimitsCreateResponse) HasData() bool`

HasData returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


