# AdminTetherSessionsEventsResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to **[]map[string]interface{}** |  | [optional] 
**NextCursor** | Pointer to **NullableString** |  | [optional] 

## Methods

### NewAdminTetherSessionsEventsResponse

`func NewAdminTetherSessionsEventsResponse() *AdminTetherSessionsEventsResponse`

NewAdminTetherSessionsEventsResponse instantiates a new AdminTetherSessionsEventsResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherSessionsEventsResponseWithDefaults

`func NewAdminTetherSessionsEventsResponseWithDefaults() *AdminTetherSessionsEventsResponse`

NewAdminTetherSessionsEventsResponseWithDefaults instantiates a new AdminTetherSessionsEventsResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminTetherSessionsEventsResponse) GetData() []map[string]interface{}`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminTetherSessionsEventsResponse) GetDataOk() (*[]map[string]interface{}, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminTetherSessionsEventsResponse) SetData(v []map[string]interface{})`

SetData sets Data field to given value.

### HasData

`func (o *AdminTetherSessionsEventsResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetNextCursor

`func (o *AdminTetherSessionsEventsResponse) GetNextCursor() string`

GetNextCursor returns the NextCursor field if non-nil, zero value otherwise.

### GetNextCursorOk

`func (o *AdminTetherSessionsEventsResponse) GetNextCursorOk() (*string, bool)`

GetNextCursorOk returns a tuple with the NextCursor field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNextCursor

`func (o *AdminTetherSessionsEventsResponse) SetNextCursor(v string)`

SetNextCursor sets NextCursor field to given value.

### HasNextCursor

`func (o *AdminTetherSessionsEventsResponse) HasNextCursor() bool`

HasNextCursor returns a boolean if a field has been set.

### SetNextCursorNil

`func (o *AdminTetherSessionsEventsResponse) SetNextCursorNil(b bool)`

 SetNextCursorNil sets the value for NextCursor to be an explicit nil

### UnsetNextCursor
`func (o *AdminTetherSessionsEventsResponse) UnsetNextCursor()`

UnsetNextCursor ensures that no value is present for NextCursor, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


