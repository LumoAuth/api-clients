# AdminAgentStopsReportResponseDataEnforcementPointsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | Pointer to **string** |  | [optional] 
**Name** | Pointer to **string** |  | [optional] 
**State** | Pointer to **string** | enforced: LumoAuth itself. confirmed: the point asked LumoAuth after the stop. until_token_expiry: it held a live token and has not asked since. not_asked_since: no live token and no question since the stop. | [optional] 
**LastCheckedAt** | Pointer to **NullableTime** |  | [optional] 
**TokenExpiresAt** | Pointer to **NullableTime** |  | [optional] 

## Methods

### NewAdminAgentStopsReportResponseDataEnforcementPointsItem

`func NewAdminAgentStopsReportResponseDataEnforcementPointsItem() *AdminAgentStopsReportResponseDataEnforcementPointsItem`

NewAdminAgentStopsReportResponseDataEnforcementPointsItem instantiates a new AdminAgentStopsReportResponseDataEnforcementPointsItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsReportResponseDataEnforcementPointsItemWithDefaults

`func NewAdminAgentStopsReportResponseDataEnforcementPointsItemWithDefaults() *AdminAgentStopsReportResponseDataEnforcementPointsItem`

NewAdminAgentStopsReportResponseDataEnforcementPointsItemWithDefaults instantiates a new AdminAgentStopsReportResponseDataEnforcementPointsItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetType

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetType(v string)`

SetType sets Type field to given value.

### HasType

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) HasType() bool`

HasType returns a boolean if a field has been set.

### GetName

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) HasName() bool`

HasName returns a boolean if a field has been set.

### GetState

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetState() string`

GetState returns the State field if non-nil, zero value otherwise.

### GetStateOk

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetStateOk() (*string, bool)`

GetStateOk returns a tuple with the State field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetState

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetState(v string)`

SetState sets State field to given value.

### HasState

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) HasState() bool`

HasState returns a boolean if a field has been set.

### GetLastCheckedAt

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetLastCheckedAt() time.Time`

GetLastCheckedAt returns the LastCheckedAt field if non-nil, zero value otherwise.

### GetLastCheckedAtOk

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetLastCheckedAtOk() (*time.Time, bool)`

GetLastCheckedAtOk returns a tuple with the LastCheckedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLastCheckedAt

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetLastCheckedAt(v time.Time)`

SetLastCheckedAt sets LastCheckedAt field to given value.

### HasLastCheckedAt

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) HasLastCheckedAt() bool`

HasLastCheckedAt returns a boolean if a field has been set.

### SetLastCheckedAtNil

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetLastCheckedAtNil(b bool)`

 SetLastCheckedAtNil sets the value for LastCheckedAt to be an explicit nil

### UnsetLastCheckedAt
`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) UnsetLastCheckedAt()`

UnsetLastCheckedAt ensures that no value is present for LastCheckedAt, not even an explicit nil
### GetTokenExpiresAt

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetTokenExpiresAt() time.Time`

GetTokenExpiresAt returns the TokenExpiresAt field if non-nil, zero value otherwise.

### GetTokenExpiresAtOk

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) GetTokenExpiresAtOk() (*time.Time, bool)`

GetTokenExpiresAtOk returns a tuple with the TokenExpiresAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTokenExpiresAt

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetTokenExpiresAt(v time.Time)`

SetTokenExpiresAt sets TokenExpiresAt field to given value.

### HasTokenExpiresAt

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) HasTokenExpiresAt() bool`

HasTokenExpiresAt returns a boolean if a field has been set.

### SetTokenExpiresAtNil

`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) SetTokenExpiresAtNil(b bool)`

 SetTokenExpiresAtNil sets the value for TokenExpiresAt to be an explicit nil

### UnsetTokenExpiresAt
`func (o *AdminAgentStopsReportResponseDataEnforcementPointsItem) UnsetTokenExpiresAt()`

UnsetTokenExpiresAt ensures that no value is present for TokenExpiresAt, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


